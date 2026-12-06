//! Builds a `#[program]` while it is compiled, so that a program that can
//! never be built is a compile error rather than a panic on first call.
//!
//! The macro lowers the body to calls on `ferisc::Builder` with ordinary
//! Rust around them (`for` loops unrolled at build time, `if`, `match`,
//! `let`). This module evaluates that code against the very `Builder` of the
//! `ferisc` crate (from `ferisc-core`, which both crates use), so it
//! reports exactly what the program would report when called.
//!
//! What the macro cannot know, a function parameter or a constant from
//! outside the function, is *unknown*. An unknown that only fills an
//! operand (a delay, a side value, a `set` value...) does not move any
//! instruction: it is given a valid stand-in value, and the layout checks
//! (32-word pages, memory size, `place`) still run. When an unknown decides
//! the layout (an `if`, a loop count, `place(n)`, a delay on a jump, which
//! decides whether the jump can be dropped) or the program calls a
//! fragment, the check stops silently and the program is checked when it is
//! built, as before.

use ferisc_core::builder::{Builder, Label};
use ferisc_core::isa::{Cond, InSource, MovDest, MovOp, MovSource, OutDest, SetDest, WaitSource};
use proc_macro2::{Span, TokenStream, TokenTree};
use std::collections::HashMap;
use syn::{BinOp, Block, Expr, Lit, Pat, RangeLimits, Stmt, UnOp};

/// Steps of evaluation before the check gives up (a long build-time loop).
const BUDGET: usize = 1_000_000;

#[derive(Clone, Debug)]
enum Val {
    Int(i128),
    Bool(bool),
    Label(Label),
    /// A variant of a `ferisc::isa` enum, by enum and variant name.
    Variant(String, String),
    Str(String),
    Unit,
    Unknown,
}

/// The check cannot decide this program: leave it to the build.
struct GiveUp;

type Eval<T> = Result<T, GiveUp>;

struct Machine {
    builder: Builder,
    scopes: Vec<HashMap<String, Val>>,
    /// Source of each statement name given to `Builder::at`.
    contexts: Vec<(&'static str, Span)>,
    steps: usize,
}

/// Errors of a `#[program]` whose layout is known at compile time. Empty
/// when the program builds, or when the check cannot tell.
pub fn program(name: &syn::Ident, side_set: Option<&Expr>, body: TokenStream) -> Vec<syn::Error> {
    if mentions(&body, "compile_error") {
        return Vec::new(); // the macro already reported a problem
    }
    let Ok(block) = syn::parse2::<Block>(quote::quote!({ #body })) else {
        return Vec::new();
    };
    let mut machine = Machine {
        builder: Builder::new(0u8),
        scopes: vec![HashMap::new()],
        contexts: Vec::new(),
        steps: 0,
    };
    let side_set = match side_set {
        None => 0,
        Some(expr) => match machine.eval(expr) {
            Ok(Val::Int(n)) => match i64::try_from(n) {
                Ok(n) => n,
                Err(_) => return Vec::new(),
            },
            _ => return Vec::new(),
        },
    };
    machine.builder = Builder::new(side_set);
    if machine.block(&block).is_err() {
        return Vec::new();
    }
    let Machine {
        builder, contexts, ..
    } = machine;
    let Err(error) = builder.finish() else {
        return Vec::new();
    };
    error
        .messages
        .iter()
        .map(|message| {
            // Messages read "`statement`: problem".
            let found = contexts.iter().find_map(|&(context, span)| {
                let rest = message
                    .strip_prefix('`')?
                    .strip_prefix(context)?
                    .strip_prefix("`: ")?;
                Some((span, rest))
            });
            match found {
                Some((span, rest)) => {
                    syn::Error::new(span, format!("ferisc program `{name}`: {rest}"))
                }
                None => syn::Error::new(name.span(), format!("ferisc program `{name}`: {message}")),
            }
        })
        .collect()
}

/// Does `tokens` contain the identifier `name`?
fn mentions(tokens: &TokenStream, name: &str) -> bool {
    tokens.clone().into_iter().any(|tree| match tree {
        TokenTree::Ident(ident) => ident == name,
        TokenTree::Group(group) => mentions(&group.stream(), name),
        _ => false,
    })
}

fn uses_builder(tokens: impl quote::ToTokens) -> bool {
    mentions(
        &tokens.to_token_stream(),
        &crate::compile::builder_ident().to_string(),
    )
}

/// A known operand, or `stand_in` for an unknown one.
fn operand(value: &Val, stand_in: i64) -> Eval<i64> {
    match value {
        Val::Int(n) => i64::try_from(*n).map_err(|_| GiveUp),
        Val::Bool(b) => Ok(i64::from(*b)),
        Val::Unknown => Ok(stand_in),
        _ => Err(GiveUp),
    }
}

fn flag(value: &Val) -> Eval<bool> {
    match value {
        Val::Bool(b) => Ok(*b),
        _ => Err(GiveUp),
    }
}

fn label(value: &Val) -> Eval<Label> {
    match value {
        Val::Label(label) => Ok(*label),
        _ => Err(GiveUp),
    }
}

/// The `ferisc::isa` variant named `enum_name::variant`.
fn variant<T: Copy + std::fmt::Debug>(all: &[T], enum_name: &str, value: &Val) -> Eval<T> {
    match value {
        Val::Variant(name, variant) if name == enum_name => all
            .iter()
            .copied()
            .find(|v| format!("{v:?}") == *variant)
            .ok_or(GiveUp),
        _ => Err(GiveUp),
    }
}

/// Wraps `n` to an integer type, `None` for other types.
fn cast(n: i128, ty: &str) -> Option<i128> {
    Some(match ty {
        "u8" => n as u8 as i128,
        "u16" => n as u16 as i128,
        "u32" => n as u32 as i128,
        "u64" | "usize" => n as u64 as i128,
        "i8" => n as i8 as i128,
        "i16" => n as i16 as i128,
        "i32" => n as i32 as i128,
        "i64" | "isize" => n as i64 as i128,
        "i128" => n,
        _ => return None,
    })
}

impl Machine {
    fn step(&mut self) -> Eval<()> {
        self.steps += 1;
        if self.steps > BUDGET {
            Err(GiveUp)
        } else {
            Ok(())
        }
    }

    fn lookup(&self, name: &str) -> Val {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .cloned()
            .unwrap_or(Val::Unknown)
    }

    fn bind(&mut self, name: String, value: Val) {
        self.scopes.last_mut().expect("a scope").insert(name, value);
    }

    fn block(&mut self, block: &Block) -> Eval<Val> {
        self.scopes.push(HashMap::new());
        let result = self.stmts(&block.stmts);
        self.scopes.pop();
        result
    }

    fn stmts(&mut self, stmts: &[Stmt]) -> Eval<Val> {
        let mut last = Val::Unit;
        for stmt in stmts {
            self.step()?;
            last = Val::Unit;
            match stmt {
                Stmt::Local(local) => {
                    let value = match &local.init {
                        Some(init) if init.diverge.is_none() => self.eval(&init.expr)?,
                        Some(init) if uses_builder(&init.expr) => return Err(GiveUp),
                        _ => Val::Unknown,
                    };
                    self.pattern(&local.pat, value);
                }
                Stmt::Item(syn::Item::Const(item)) => {
                    let value = self.eval(&item.expr)?;
                    self.bind(item.ident.to_string(), value);
                }
                Stmt::Item(_) => {}
                // `assert!` and the like: they cannot add instructions.
                Stmt::Macro(_) => {}
                Stmt::Expr(expr, semi) => {
                    let value = self.eval(expr)?;
                    if semi.is_none() {
                        last = value;
                    }
                }
            }
        }
        Ok(last)
    }

    /// Binds the names of a `let` pattern.
    fn pattern(&mut self, pat: &Pat, value: Val) {
        match pat {
            Pat::Ident(ident) if ident.subpat.is_none() => {
                self.bind(ident.ident.to_string(), value)
            }
            Pat::Type(typed) => {
                let value = match (&value, &*typed.ty) {
                    (Val::Int(n), syn::Type::Path(path)) => match path.path.get_ident() {
                        Some(ty) => cast(*n, &ty.to_string()).map_or(Val::Unknown, Val::Int),
                        None => Val::Unknown,
                    },
                    _ => value,
                };
                self.pattern(&typed.pat, value)
            }
            other => {
                // Any name in another pattern: unknown.
                struct Names<'a>(&'a mut Vec<String>);
                impl<'ast> syn::visit::Visit<'ast> for Names<'_> {
                    fn visit_pat_ident(&mut self, node: &'ast syn::PatIdent) {
                        self.0.push(node.ident.to_string());
                    }
                }
                let mut names = Vec::new();
                syn::visit::Visit::visit_pat(&mut Names(&mut names), other);
                for name in names {
                    self.bind(name, Val::Unknown);
                }
            }
        }
    }

    fn eval(&mut self, expr: &Expr) -> Eval<Val> {
        self.step()?;
        Ok(match expr {
            Expr::Lit(lit) => match &lit.lit {
                Lit::Int(int) => int.base10_parse::<i128>().map_or(Val::Unknown, Val::Int),
                Lit::Bool(b) => Val::Bool(b.value),
                Lit::Str(s) => Val::Str(s.value()),
                _ => Val::Unknown,
            },
            Expr::Path(path) if path.qself.is_none() => {
                let segments: Vec<String> = path
                    .path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect();
                match segments.as_slice() {
                    [name] => self.lookup(name),
                    [first, .., isa, enum_name, variant] if first == "ferisc" && isa == "isa" => {
                        Val::Variant(enum_name.clone(), variant.clone())
                    }
                    _ => Val::Unknown,
                }
            }
            Expr::Paren(paren) => self.eval(&paren.expr)?,
            Expr::Group(group) => self.eval(&group.expr)?,
            Expr::Block(block) => self.block(&block.block)?,
            Expr::Unary(unary) => match (&unary.op, self.eval(&unary.expr)?) {
                (UnOp::Neg(_), Val::Int(n)) => n.checked_neg().map_or(Val::Unknown, Val::Int),
                (UnOp::Not(_), Val::Bool(b)) => Val::Bool(!b),
                _ => Val::Unknown,
            },
            Expr::Binary(binary) => self.binary(binary)?,
            Expr::Cast(node) => match (self.eval(&node.expr)?, &*node.ty) {
                (Val::Int(n), syn::Type::Path(path)) => match path.path.get_ident() {
                    Some(ty) => cast(n, &ty.to_string()).map_or(Val::Unknown, Val::Int),
                    None => Val::Unknown,
                },
                (Val::Bool(b), syn::Type::Path(_)) => Val::Int(i128::from(b)),
                _ => Val::Unknown,
            },
            Expr::If(node) => {
                if matches!(&*node.cond, Expr::Let(_)) {
                    return Err(GiveUp);
                }
                match self.eval(&node.cond)? {
                    Val::Bool(true) => self.block(&node.then_branch)?,
                    Val::Bool(false) => match &node.else_branch {
                        Some((_, otherwise)) => self.eval(otherwise)?,
                        None => Val::Unit,
                    },
                    _ => return Err(GiveUp),
                }
            }
            Expr::Match(node) => self.match_(node)?,
            Expr::ForLoop(node) => {
                let Expr::Range(range) = &*node.expr else {
                    return Err(GiveUp);
                };
                let bound = |machine: &mut Machine, expr: &Option<Box<Expr>>| match expr {
                    Some(expr) => match machine.eval(expr)? {
                        Val::Int(n) => Ok(n),
                        _ => Err(GiveUp),
                    },
                    None => Err(GiveUp),
                };
                let start = bound(self, &range.start)?;
                let mut end = bound(self, &range.end)?;
                if matches!(range.limits, RangeLimits::Closed(_)) {
                    end += 1;
                }
                for n in start..end {
                    self.step()?;
                    self.scopes.push(HashMap::new());
                    self.pattern(&node.pat, Val::Int(n));
                    let result = self.block(&node.body);
                    self.scopes.pop();
                    result?;
                }
                Val::Unit
            }
            Expr::While(node) => {
                loop {
                    self.step()?;
                    match self.eval(&node.cond)? {
                        Val::Bool(true) => {
                            self.block(&node.body)?;
                        }
                        Val::Bool(false) => break,
                        _ => return Err(GiveUp),
                    }
                }
                Val::Unit
            }
            Expr::MethodCall(_) => self.method_chain(expr)?,
            // `::ferisc::Fragment::emit(..)`: instructions the check cannot see.
            _ if uses_builder(expr) => return Err(GiveUp),
            Expr::Macro(_) => Val::Unit,
            _ => Val::Unknown,
        })
    }

    fn binary(&mut self, binary: &syn::ExprBinary) -> Eval<Val> {
        let left = self.eval(&binary.left)?;
        // `&&` and `||` stop early, like Rust.
        match (&binary.op, &left) {
            (BinOp::And(_), Val::Bool(false)) => return Ok(Val::Bool(false)),
            (BinOp::Or(_), Val::Bool(true)) => return Ok(Val::Bool(true)),
            (BinOp::And(_) | BinOp::Or(_), Val::Unknown) => return Ok(Val::Unknown),
            _ => {}
        }
        let right = self.eval(&binary.right)?;
        Ok(match (left, right) {
            (Val::Int(a), Val::Int(b)) => {
                let int = |n: Option<i128>| n.map_or(Val::Unknown, Val::Int);
                let shift = u32::try_from(b).ok().filter(|&b| b < 128);
                match binary.op {
                    BinOp::Add(_) => int(a.checked_add(b)),
                    BinOp::Sub(_) => int(a.checked_sub(b)),
                    BinOp::Mul(_) => int(a.checked_mul(b)),
                    BinOp::Div(_) => int(a.checked_div(b)),
                    BinOp::Rem(_) => int(a.checked_rem(b)),
                    BinOp::Shl(_) => int(shift.and_then(|b| a.checked_shl(b))),
                    BinOp::Shr(_) => int(shift.and_then(|b| a.checked_shr(b))),
                    BinOp::BitAnd(_) => Val::Int(a & b),
                    BinOp::BitOr(_) => Val::Int(a | b),
                    BinOp::BitXor(_) => Val::Int(a ^ b),
                    BinOp::Eq(_) => Val::Bool(a == b),
                    BinOp::Ne(_) => Val::Bool(a != b),
                    BinOp::Lt(_) => Val::Bool(a < b),
                    BinOp::Le(_) => Val::Bool(a <= b),
                    BinOp::Gt(_) => Val::Bool(a > b),
                    BinOp::Ge(_) => Val::Bool(a >= b),
                    _ => Val::Unknown,
                }
            }
            (Val::Bool(a), Val::Bool(b)) => match binary.op {
                BinOp::And(_) | BinOp::BitAnd(_) => Val::Bool(a & b),
                BinOp::Or(_) | BinOp::BitOr(_) => Val::Bool(a | b),
                BinOp::BitXor(_) | BinOp::Ne(_) => Val::Bool(a != b),
                BinOp::Eq(_) => Val::Bool(a == b),
                _ => Val::Unknown,
            },
            _ => Val::Unknown,
        })
    }

    fn match_(&mut self, node: &syn::ExprMatch) -> Eval<Val> {
        let Val::Int(scrutinee) = self.eval(&node.expr)? else {
            return Err(GiveUp);
        };
        for arm in &node.arms {
            self.scopes.push(HashMap::new());
            let chosen = self.arm(&arm.pat, scrutinee);
            let result = match chosen {
                Ok(true) => Some(self.eval(&arm.body)),
                Ok(false) => None,
                Err(give_up) => Some(Err(give_up)),
            };
            self.scopes.pop();
            if let Some(result) = result {
                return result;
            }
        }
        Err(GiveUp)
    }

    /// Does `pat` match `n`? Binds its name, if it has one.
    fn arm(&mut self, pat: &Pat, n: i128) -> Eval<bool> {
        let int = |machine: &mut Machine, expr: &Expr| match machine.eval(expr)? {
            Val::Int(n) => Ok(n),
            _ => Err(GiveUp),
        };
        Ok(match pat {
            Pat::Wild(_) => true,
            Pat::Ident(ident)
                if ident.subpat.is_none()
                    && ident.ident.to_string().starts_with(char::is_lowercase) =>
            {
                self.bind(ident.ident.to_string(), Val::Int(n));
                true
            }
            Pat::Lit(lit) => int(self, &Expr::Lit(lit.clone()))? == n,
            Pat::Range(range) => {
                let low = match &range.start {
                    Some(start) => int(self, start)?,
                    None => i128::MIN,
                };
                let high = match &range.end {
                    Some(end) => int(self, end)?,
                    None => i128::MAX,
                };
                match range.limits {
                    RangeLimits::Closed(_) => (low..=high).contains(&n),
                    RangeLimits::HalfOpen(_) => (low..high).contains(&n),
                }
            }
            Pat::Or(or) => {
                for case in &or.cases {
                    if self.arm(case, n)? {
                        return Ok(true);
                    }
                }
                false
            }
            Pat::Paren(paren) => self.arm(&paren.pat, n)?,
            Pat::Guard(guard) => {
                self.arm(&guard.pat, n)?
                    && match self.eval(&guard.guard)? {
                        Val::Bool(b) => b,
                        _ => return Err(GiveUp),
                    }
            }
            _ => return Err(GiveUp),
        })
    }

    /// `builder.op(..).side(..).delay(..).synthetic()`, or another method
    /// call, which is unknown.
    fn method_chain(&mut self, expr: &Expr) -> Eval<Val> {
        let mut chain = Vec::new();
        let mut base = expr;
        while let Expr::MethodCall(call) = base {
            chain.push(call);
            base = &call.receiver;
        }
        let builder = crate::compile::builder_ident().to_string();
        let on_builder = matches!(base, Expr::Path(path) if path.path.is_ident(&builder));
        if !on_builder {
            return if uses_builder(expr) {
                Err(GiveUp)
            } else {
                Ok(Val::Unknown)
            };
        }
        let call = chain.pop().expect("a method call");
        let mut args = Vec::new();
        for arg in &call.args {
            args.push(self.eval(arg)?);
        }
        // The modifiers, in source order. Their values cannot build
        // instructions, so evaluating them before the instruction is emitted
        // changes nothing (and `Emitted` holds the builder).
        let mut mods = Vec::new();
        for call in chain.iter().rev() {
            let mut values = Vec::new();
            for arg in &call.args {
                values.push(self.eval(arg)?);
            }
            mods.push((call.method.to_string(), values));
        }
        let method = call.method.to_string();
        if method == "at" {
            let (
                Some(Expr::Lit(syn::ExprLit {
                    lit: Lit::Str(text),
                    ..
                })),
                Some(Val::Str(value)),
            ) = (call.args.first(), args.first())
            else {
                return Err(GiveUp);
            };
            let context: &'static str = Box::leak(value.clone().into_boxed_str());
            self.contexts.push((context, text.span()));
            self.builder.at(context);
            return Ok(Val::Unit);
        }
        let b = &mut self.builder;
        let arg = |n: usize| args.get(n).ok_or(GiveUp);
        let mut emitted = match method.as_str() {
            "label" => return Ok(Val::Label(b.label())),
            "here" => return Ok(Val::Label(b.here())),
            "bind" => {
                b.bind(label(arg(0)?)?);
                return Ok(Val::Unit);
            }
            "name" => {
                let Val::Str(name) = arg(1)? else {
                    return Err(GiveUp);
                };
                b.name(label(arg(0)?)?, name);
                return Ok(Val::Unit);
            }
            "wrap_target" => {
                b.wrap_target();
                return Ok(Val::Unit);
            }
            "wrap" => {
                b.wrap();
                return Ok(Val::Unit);
            }
            "place" => {
                let Val::Int(address) = arg(0)? else {
                    return Err(GiveUp);
                };
                b.place(i64::try_from(*address).map_err(|_| GiveUp)?);
                return Ok(Val::Unit);
            }
            "jmp" => b.jmp(variant(Cond::ALL, "Cond", arg(0)?)?, label(arg(1)?)?),
            "wait" => b.wait(
                operand(arg(0)?, 0)?,
                variant(WaitSource::ALL, "WaitSource", arg(1)?)?,
                operand(arg(2)?, 0)?,
            ),
            "input" => b.input(
                variant(InSource::ALL, "InSource", arg(0)?)?,
                operand(arg(1)?, 1)?,
            ),
            "out" => b.out(
                variant(OutDest::ALL, "OutDest", arg(0)?)?,
                operand(arg(1)?, 1)?,
            ),
            "push" => b.push(flag(arg(0)?)?, flag(arg(1)?)?),
            "pull" => b.pull(flag(arg(0)?)?, flag(arg(1)?)?),
            "mov" => b.mov(
                variant(MovDest::ALL, "MovDest", arg(0)?)?,
                variant(MovOp::ALL, "MovOp", arg(1)?)?,
                variant(MovSource::ALL, "MovSource", arg(2)?)?,
            ),
            "irq" => b.irq(flag(arg(0)?)?, operand(arg(1)?, 0)?),
            "set" => b.set(
                variant(SetDest::ALL, "SetDest", arg(0)?)?,
                operand(arg(1)?, 0)?,
            ),
            "nop" => b.nop(),
            _ => return Err(GiveUp),
        };
        for (modifier, values) in &mods {
            emitted = match (modifier.as_str(), values.as_slice()) {
                ("side", [value]) => emitted.side(operand(value, 0)?),
                // Whether a jump can be dropped depends on its delay.
                ("delay", [Val::Unknown]) if method == "jmp" => return Err(GiveUp),
                ("delay", [value]) => emitted.delay(operand(value, 0)?),
                ("synthetic", []) => emitted.synthetic(),
                _ => return Err(GiveUp),
            };
        }
        Ok(Val::Unit)
    }
}
