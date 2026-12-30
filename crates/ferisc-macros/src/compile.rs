//! Lowers the statements of a ferisc function to calls on `ferisc::Builder`.
//!
//! Everything that names a state machine register or an instruction becomes
//! an instruction; every other expression is left to Rust and evaluated when
//! the program is built.

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{ToTokens, format_ident, quote};
use syn::visit::Visit;
use syn::visit_mut::VisitMut;
use syn::{
    Attribute, BinOp, Block, Expr, ExprBlock, ExprCall, ExprForLoop, ExprIf, ExprLoop, ExprMatch,
    ExprWhile, Ident, Lifetime, Pat, RangeLimits, Stmt, UnOp,
};

const REGISTERS: &[&str] = &[
    "x", "y", "pins", "pindirs", "pc", "null", "crc", "status", "time", "isr", "osr",
];

pub fn is_register(ident: &Ident) -> bool {
    REGISTERS.iter().any(|name| ident == name)
}

pub fn builder_ident() -> Ident {
    Ident::new("__ferisc_b", Span::mixed_site())
}

fn error<T>(tokens: impl ToTokens, message: impl std::fmt::Display) -> syn::Result<T> {
    Err(syn::Error::new_spanned(tokens, message))
}

/// The register an expression names, if it is a bare register.
fn register(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(path) if path.qself.is_none() => path
            .path
            .get_ident()
            .filter(|ident| is_register(ident))
            .map(Ident::to_string),
        Expr::Paren(paren) => register(&paren.expr),
        _ => None,
    }
}

fn mentions_register(tokens: TokenStream) -> bool {
    tokens.into_iter().any(|tree| match tree {
        TokenTree::Ident(ident) => is_register(&ident),
        TokenTree::Group(group) => mentions_register(group.stream()),
        _ => false,
    })
}

/// Source text of a statement, for build-time error messages.
fn text(tokens: impl ToTokens) -> String {
    let mut text = tokens.to_token_stream().to_string();
    for (from, to) in [
        (" (", "("),
        ("( ", "("),
        (" )", ")"),
        (" ,", ","),
        (" . ", "."),
        (" ;", ";"),
        ("! ", "!"),
    ] {
        text = text.replace(from, to);
    }
    text
}

fn variant(
    enum_name: &str,
    register: &str,
    allowed: &[&str],
    at: &Expr,
    role: &str,
) -> syn::Result<TokenStream> {
    if !allowed.contains(&register) {
        return error(
            at,
            format!(
                "`{register}` cannot be {role}; expected one of: {}",
                allowed.join(", ")
            ),
        );
    }
    let enum_name = format_ident!("{enum_name}");
    let mut name = register.to_string();
    name[..1].make_ascii_uppercase();
    let variant = format_ident!("{name}");
    Ok(quote!(::ferisc::isa::#enum_name::#variant))
}

/// Looks up `expr` as a register in the role of `enum_name`.
fn operand(enum_name: &str, expr: &Expr, allowed: &[&str], role: &str) -> syn::Result<TokenStream> {
    match register(expr) {
        Some(name) => variant(enum_name, &name, allowed, expr, role),
        None => error(
            expr,
            format!("expected {role}: one of {}", allowed.join(", ")),
        ),
    }
}

/// Is `expr` a builtin call followed by methods, `pull().if_empty()`,
/// possibly negated?
fn builtin_chain(expr: &Expr) -> bool {
    match expr {
        Expr::MethodCall(call) => builtin_chain(&call.receiver),
        Expr::Paren(paren) => builtin_chain(&paren.expr),
        Expr::Unary(unary) if matches!(unary.op, UnOp::Not(_)) => builtin_chain(&unary.expr),
        Expr::Call(call) => call_name(call).is_some_and(|name| BUILTINS.contains(&name.as_str())),
        _ => false,
    }
}

/// Are all the methods of a builtin chain methods of `Step` or `Condition`?
/// An unknown one is reported once, by the statement itself.
fn known_methods(expr: &Expr) -> bool {
    match expr {
        Expr::MethodCall(call) => {
            STEP_METHODS.contains(&call.method.to_string().as_str())
                && known_methods(&call.receiver)
        }
        Expr::Paren(paren) => known_methods(&paren.expr),
        Expr::Unary(unary) => known_methods(&unary.expr),
        _ => true,
    }
}

/// Spells the builtins of an expression `::ferisc::builtins::name`, each
/// name keeping its place in the source.
struct Qualify;

impl Qualify {
    fn path(ident: &Ident) -> Expr {
        syn::parse_quote!(::ferisc::builtins::#ident)
    }
}

impl VisitMut for Qualify {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Path(path) if path.qself.is_none() => {
                if let Some(ident) = path.path.get_ident().filter(|ident| is_register(ident)) {
                    *expr = Qualify::path(ident);
                }
            }
            _ => syn::visit_mut::visit_expr_mut(self, expr),
        }
    }

    fn visit_expr_call_mut(&mut self, call: &mut ExprCall) {
        let builtin = match &*call.func {
            Expr::Path(path) if path.qself.is_none() => path
                .path
                .get_ident()
                .filter(|ident| BUILTINS.contains(&ident.to_string().as_str()))
                .cloned(),
            _ => None,
        };
        // `wait(pin(0) == 0)`: Rust's `==` gives a `bool`, so the level goes
        // through a method of `WaitOn` instead.
        if builtin.as_ref().is_some_and(|ident| ident == "wait")
            && let Some(Expr::Binary(binary)) = call.args.first_mut()
            && matches!(binary.op, BinOp::Eq(_))
        {
            let (on, level) = (&binary.left, &binary.right);
            call.args[0] = syn::parse_quote!(#on.__level(#level));
        }
        match builtin {
            Some(ident) => *call.func = Qualify::path(&ident),
            None => self.visit_expr_mut(&mut call.func),
        }
        for arg in &mut call.args {
            self.visit_expr_mut(arg);
        }
    }
}

/// The builtin call of a statement or of a condition as Rust reads it, on
/// the items of `ferisc::builtins`, for rust-analyzer alone: this is where
/// it finds the parameters to show while the arguments are typed. rustc
/// never sees it, so it costs a build nothing and cannot fail one.
fn editor_view(expr: &Expr) -> TokenStream {
    let call = match expr {
        Expr::If(node) => &*node.cond,
        Expr::While(node) => match &*node.cond {
            Expr::Block(ExprBlock {
                label: None, block, ..
            }) if node.body.stmts.is_empty() => match block.stmts.last() {
                Some(Stmt::Expr(test, None)) => test,
                _ => return TokenStream::new(),
            },
            test => test,
        },
        other => other,
    };
    if !builtin_chain(call) || !known_methods(call) {
        return TokenStream::new();
    }
    let mut call = call.clone();
    Qualify.visit_expr_mut(&mut call);
    quote!(#[cfg(rust_analyzer)] let _ = || #call;)
}

const SET_DESTS: &[&str] = &["pins", "x", "y", "pindirs"];
const OUT_DESTS: &[&str] = &["pins", "x", "y", "null", "pindirs", "pc", "isr"];
const IN_SOURCES: &[&str] = &["pins", "x", "y", "null", "isr", "osr"];
const MOV_DESTS: &[&str] = &["pins", "x", "y", "crc", "pc", "isr", "osr"];
const MOV_SOURCES: &[&str] = &["pins", "x", "y", "null", "crc", "status", "time", "isr", "osr"];

/// Side-set, delay and `push`/`pull` options of one statement.
#[derive(Default)]
struct Mods {
    side: Option<Expr>,
    delay: Option<Expr>,
    if_full: bool,
    if_empty: bool,
    noblock: bool,
}

impl Mods {
    fn is_empty(&self) -> bool {
        self.side.is_none() && self.delay.is_none() && !self.flags()
    }

    fn flags(&self) -> bool {
        self.if_full || self.if_empty || self.noblock
    }

    /// `.side(..).delay(..)` to append to an emitted instruction.
    fn chain(&self) -> TokenStream {
        let side = self.side.iter();
        let delay = self.delay.iter();
        quote!(#(.side(#side))* #(.delay(#delay))*)
    }

    /// The side-set alone: what the extra jumps of a construct inherit.
    fn side_chain(&self) -> TokenStream {
        let side = self.side.iter();
        quote!(#(.side(#side))*)
    }

    fn set(slot: &mut Option<Expr>, value: Expr, name: &str) -> syn::Result<()> {
        if slot.is_some() {
            return error(&value, format!("`{name}` given twice"));
        }
        *slot = Some(value);
        Ok(())
    }

    fn attributes(&mut self, attrs: &[Attribute]) -> syn::Result<()> {
        for attr in attrs {
            if attr.path().is_ident("side") {
                Mods::set(&mut self.side, attr.parse_args()?, "side")?;
            } else if attr.path().is_ident("delay") {
                Mods::set(&mut self.delay, attr.parse_args()?, "delay")?;
            } else {
                return error(
                    attr,
                    "unknown attribute, expected `#[side(n)]` or `#[delay(n)]`",
                );
            }
        }
        Ok(())
    }

    /// Strips trailing `.side(n)`, `.delay(n)` and option calls from `expr`.
    fn methods<'a>(&mut self, mut expr: &'a Expr) -> syn::Result<&'a Expr> {
        loop {
            match expr {
                Expr::MethodCall(call) => {
                    let name = call.method.to_string();
                    let one = || match call.args.len() {
                        1 => Ok(call.args[0].clone()),
                        _ => error(call, format!("`.{name}(n)` takes one value")),
                    };
                    let none = || match call.args.len() {
                        0 => Ok(true),
                        _ => error(call, format!("`.{name}()` takes no argument")),
                    };
                    match name.as_str() {
                        "side" => Mods::set(&mut self.side, one()?, "side")?,
                        "delay" => Mods::set(&mut self.delay, one()?, "delay")?,
                        "if_full" => self.if_full = none()?,
                        "if_empty" => self.if_empty = none()?,
                        "noblock" => self.noblock = none()?,
                        _ => return Ok(expr),
                    }
                    expr = &call.receiver;
                }
                Expr::Paren(paren) if matches!(&*paren.expr, Expr::MethodCall(_)) => {
                    expr = &paren.expr
                }
                _ => return Ok(expr),
            }
        }
    }
}

/// Takes the attributes of a statement. They sit on the expression itself or,
/// for `a = b` and `a.b()`, on its leftmost operand.
fn take_attributes(expr: &mut Expr, out: &mut Vec<Attribute>) {
    macro_rules! own {
        ($($variant:ident),*) => {
            match expr {
                $(Expr::$variant(inner) => out.append(&mut inner.attrs),)*
                _ => {}
            }
        };
    }
    own!(
        Assign, Binary, Block, Break, Call, Continue, ForLoop, If, Loop, Macro, Match, MethodCall,
        Paren, Path, Return, Unary, While, Lit, Field, Index, Range, Cast, Reference, Tuple, Array
    );
    match expr {
        Expr::Assign(assign) => take_attributes(&mut assign.left, out),
        Expr::Binary(binary) => take_attributes(&mut binary.left, out),
        Expr::MethodCall(call) => take_attributes(&mut call.receiver, out),
        Expr::Call(call) => take_attributes(&mut call.func, out),
        _ => {}
    }
}

/// A condition the hardware can jump on, possibly negated.
struct Condition {
    /// `ferisc::isa::Cond` variant.
    cond: TokenStream,
    negated: bool,
    mods: Mods,
}

fn cond(name: &str) -> TokenStream {
    let name = format_ident!("{name}");
    quote!(::ferisc::isa::Cond::#name)
}

fn is_zero(expr: &Expr) -> bool {
    match expr {
        Expr::Lit(lit) => matches!(&lit.lit, syn::Lit::Int(int) if int.base10_digits() == "0"),
        Expr::Paren(paren) => is_zero(&paren.expr),
        _ => false,
    }
}

const CONDITIONS: &str = "conditions are `x == 0`, `y == 0`, `x != y`, `dec(x)`, `dec(y)`, `jmp_pin()`, \
                          `osr_empty()` and their negations";

/// `Ok(None)` when `expr` does not involve the state machine: Rust decides it at build time.
fn condition(expr: &Expr) -> syn::Result<Option<Condition>> {
    let mut mods = Mods::default();
    let mut negated = false;
    let mut inner = expr;
    loop {
        inner = mods.methods(inner)?;
        match inner {
            Expr::Paren(paren) => inner = &paren.expr,
            Expr::Unary(unary) if matches!(unary.op, UnOp::Not(_)) => {
                negated = !negated;
                inner = &unary.expr;
            }
            _ => break,
        }
    }
    if mods.flags() {
        return error(
            expr,
            "`if_full`, `if_empty` and `noblock` belong to `push()` and `pull()`",
        );
    }
    let found = match inner {
        Expr::Binary(binary) => {
            let (left, right) = (register(&binary.left), register(&binary.right));
            let equal = match binary.op {
                BinOp::Eq(_) => Some(true),
                BinOp::Ne(_) => Some(false),
                _ => None,
            };
            match (equal, left.as_deref(), right.as_deref()) {
                (Some(equal), Some(reg @ ("x" | "y")), None) if is_zero(&binary.right) => {
                    Some((if reg == "x" { "XZero" } else { "YZero" }, !equal))
                }
                (Some(equal), None, Some(reg @ ("x" | "y"))) if is_zero(&binary.left) => {
                    Some((if reg == "x" { "XZero" } else { "YZero" }, !equal))
                }
                (Some(equal), Some("x"), Some("y")) | (Some(equal), Some("y"), Some("x")) => {
                    Some(("XNotY", equal))
                }
                _ => None,
            }
        }
        Expr::Call(call) => match (call_name(call).as_deref(), call.args.len()) {
            (Some("dec"), 1) => match register(&call.args[0]).as_deref() {
                Some("x") => Some(("XDec", false)),
                Some("y") => Some(("YDec", false)),
                _ => return error(&call.args[0], "`dec` counts down `x` or `y`"),
            },
            (Some("jmp_pin"), 0) => Some(("Pin", false)),
            (Some("osr_empty"), 0) => Some(("OsrNotEmpty", true)),
            _ => None,
        },
        _ => None,
    };
    match found {
        Some((name, flip)) => Ok(Some(Condition {
            cond: cond(name),
            negated: negated != flip,
            mods,
        })),
        None if mentions_register(inner.to_token_stream()) => error(
            inner,
            format!("the state machine cannot test this; {CONDITIONS}"),
        ),
        None if !mods.is_empty() => error(
            expr,
            "`side` and `delay` apply to a jump, and this condition is decided at build time",
        ),
        None => Ok(None),
    }
}

fn call_name(call: &ExprCall) -> Option<String> {
    match &*call.func {
        Expr::Path(path) if path.qself.is_none() => path.path.get_ident().map(Ident::to_string),
        _ => None,
    }
}

/// Where `break` and `continue` go.
struct Frame {
    name: Option<String>,
    end: Ident,
    /// `None` for a labeled block, which only takes `break`.
    next: Option<Ident>,
    /// A loop unrolled by Rust at build time.
    unrolled: bool,
}

struct Compiler {
    builder: Ident,
    frames: Vec<Frame>,
    labels: usize,
    /// Target of `return`: the end of the function.
    exit: Ident,
}

/// Compiles a function body. `top_level` lets a final `loop` use the hardware wrap.
///
/// A statement that does not compile becomes its error, and the others are
/// compiled all the same: the function keeps its signature for its callers,
/// every error is reported at once, and an editor keeps documenting and
/// completing the rest of the body while a line is being typed.
pub fn body(stmts: &[Stmt], top_level: bool) -> TokenStream {
    let mut compiler = Compiler {
        builder: builder_ident(),
        frames: Vec::new(),
        labels: 0,
        exit: Ident::new("__ferisc_exit", Span::mixed_site()),
    };
    let (builder, exit) = (compiler.builder.clone(), compiler.exit.clone());
    let code = compiler.stmts(stmts, top_level);
    let mut refs = TokenStream::new();
    for stmt in stmts {
        builtin_refs(stmt.to_token_stream(), &mut refs);
    }
    // The references come last: an editor looks for the call around an
    // argument in the first place the argument appears.
    quote! {
        let #exit = #builder.label();
        #code
        #builder.bind(#exit);
        #[allow(clippy::let_underscore_untyped)]
        { #refs }
    }
}

/// Builtin instructions and conditions, documented in `ferisc::builtins`.
pub const BUILTINS: &[&str] = &[
    "shift_out",
    "shift_in",
    "set",
    "pull",
    "push",
    "wait",
    "irq_set",
    "irq_clear",
    "nop",
    "reverse",
    "pin",
    "gpio",
    "irq",
    "deadline",
    "dec",
    "jmp_pin",
    "osr_empty",
    "place",
];
/// Methods (and attributes) of `ferisc::builtins::Step`.
const STEP_METHODS: &[&str] = &["side", "delay", "if_full", "if_empty", "noblock"];

/// `let _ = ::ferisc::builtins::name;` for every builtin named in `tokens`,
/// with the span of the name: an editor then shows the builtin's
/// documentation on hover and can go to its definition.
pub fn builtin_refs(tokens: TokenStream, out: &mut TokenStream) {
    for tree in tokens {
        match tree {
            TokenTree::Ident(ident) => {
                let name = ident.to_string();
                if name == "side" || name == "delay" {
                    out.extend(quote!(let _: fn(_, u32) -> _ = ::ferisc::builtins::Step::#ident;));
                } else if STEP_METHODS.contains(&name.as_str()) {
                    out.extend(quote!(let _ = ::ferisc::builtins::Step::#ident;));
                } else if BUILTINS.contains(&name.as_str()) || is_register(&ident) {
                    out.extend(
                        quote!(#[allow(unused_imports)] use ::ferisc::builtins::#ident as _;),
                    );
                }
            }
            TokenTree::Group(group) => builtin_refs(group.stream(), out),
            _ => {}
        }
    }
}

/// Does a loop body leave the loop (named `name`, if it has a name)?
struct Breaks<'a> {
    name: Option<&'a str>,
    depth: usize,
    found: bool,
}

impl<'ast> Visit<'ast> for Breaks<'_> {
    fn visit_expr_break(&mut self, node: &'ast syn::ExprBreak) {
        match (&node.label, self.name) {
            (None, _) => self.found |= self.depth == 0,
            (Some(label), Some(name)) => self.found |= label.ident == name,
            (Some(_), None) => {}
        }
    }
    // `return` restarts the program, which is not where a wrapped loop restarts.
    fn visit_expr_return(&mut self, _: &'ast syn::ExprReturn) {
        self.found = true;
    }
    fn visit_expr_loop(&mut self, node: &'ast ExprLoop) {
        self.depth += 1;
        syn::visit::visit_expr_loop(self, node);
        self.depth -= 1;
    }
    fn visit_expr_while(&mut self, node: &'ast ExprWhile) {
        self.depth += 1;
        syn::visit::visit_expr_while(self, node);
        self.depth -= 1;
    }
    fn visit_expr_for_loop(&mut self, node: &'ast ExprForLoop) {
        self.depth += 1;
        syn::visit::visit_expr_for_loop(self, node);
        self.depth -= 1;
    }
}

impl Compiler {
    fn label(&mut self) -> Ident {
        self.labels += 1;
        Ident::new(&format!("__ferisc_l{}", self.labels), Span::mixed_site())
    }

    fn at(&self, tokens: impl ToTokens) -> TokenStream {
        let span = syn::spanned::Spanned::span(&tokens.to_token_stream());
        self.at_span(tokens, span)
    }

    /// `at` for a statement whose text starts with a keyword the macro
    /// wrote: `span` is where the statement is in the source, for errors
    /// found at compile time.
    fn at_span(&self, tokens: impl ToTokens, span: Span) -> TokenStream {
        let builder = &self.builder;
        let text = syn::LitStr::new(&text(tokens), span);
        quote!(#builder.at(#text);)
    }

    fn stmts(&mut self, stmts: &[Stmt], top_level: bool) -> TokenStream {
        let mut out = TokenStream::new();
        for (index, stmt) in stmts.iter().enumerate() {
            let last = top_level && index + 1 == stmts.len();
            if let Stmt::Expr(expr, _) = stmt {
                out.extend(editor_view(expr));
            }
            let depth = self.frames.len();
            out.extend(self.stmt(stmt, last).unwrap_or_else(|error| {
                self.frames.truncate(depth);
                error.into_compile_error()
            }));
        }
        out
    }

    fn block(&mut self, block: &Block) -> TokenStream {
        let code = self.stmts(&block.stmts, false);
        quote!({ #code })
    }

    fn stmt(&mut self, stmt: &Stmt, last: bool) -> syn::Result<TokenStream> {
        match stmt {
            Stmt::Local(local) => {
                struct Bound(Option<Ident>);
                impl<'ast> Visit<'ast> for Bound {
                    fn visit_pat_ident(&mut self, node: &'ast syn::PatIdent) {
                        if is_register(&node.ident) {
                            self.0 = Some(node.ident.clone());
                        }
                    }
                }
                let mut bound = Bound(None);
                bound.visit_pat(&local.pat);
                if let Some(ident) = bound.0 {
                    return error(
                        &ident,
                        format!("`{ident}` is a state machine register, pick another name"),
                    );
                }
                if let Some(init) = &local.init
                    && mentions_register(init.expr.to_token_stream())
                {
                    return error(
                        &init.expr,
                        "registers only exist on the chip: a `let` holds a build-time value",
                    );
                }
                Ok(local.to_token_stream())
            }
            Stmt::Item(item) => Ok(item.to_token_stream()),
            Stmt::Macro(mac) => Ok(mac.to_token_stream()),
            Stmt::Expr(expr, _) => {
                let mut expr = expr.clone();
                let mut attrs = Vec::new();
                take_attributes(&mut expr, &mut attrs);
                let mut mods = Mods::default();
                mods.attributes(&attrs)?;
                self.expr(&expr, mods, last)
            }
        }
    }

    fn expr(&mut self, expr: &Expr, mut mods: Mods, last: bool) -> syn::Result<TokenStream> {
        let builder = self.builder.clone();
        let no_mods = |mods: &Mods, what: &str| match mods.is_empty() {
            true => Ok(()),
            false => error(expr, format!("`side` and `delay` do not apply to {what}")),
        };
        match expr {
            Expr::Loop(node) => self.loop_(node, mods, last),
            Expr::While(node) => self.while_(node, mods),
            Expr::ForLoop(node) => self.for_(node, mods),
            Expr::If(node) => {
                no_mods(
                    &mods,
                    "an `if`; put `.side(n)` or `.delay(n)` on its condition",
                )?;
                self.if_(node)
            }
            Expr::Match(node) => {
                no_mods(&mods, "a `match`")?;
                self.match_(node)
            }
            Expr::Block(ExprBlock {
                label: None, block, ..
            }) => {
                no_mods(&mods, "a block")?;
                Ok(self.block(block))
            }
            Expr::Block(ExprBlock {
                label: Some(label),
                block,
                ..
            }) => {
                no_mods(&mods, "a block")?;
                let end = self.label();
                self.frames.push(Frame {
                    name: Some(label.name.ident.to_string()),
                    end: end.clone(),
                    next: None,
                    unrolled: false,
                });
                let code = self.block(block);
                self.frames.pop();
                Ok(quote! { let #end = #builder.label(); #code #builder.bind(#end); })
            }
            Expr::Break(node) => {
                if let Some(value) = &node.expr {
                    return error(value, "`break` cannot carry a value here");
                }
                let target = self.target(node.label.as_ref(), false, expr)?;
                let (at, chain) = (self.at(expr), mods.chain());
                Ok(quote! { #at #builder.jmp(::ferisc::isa::Cond::Always, #target) #chain; })
            }
            Expr::Continue(node) => {
                let target = self.target(node.label.as_ref(), true, expr)?;
                let (at, chain) = (self.at(expr), mods.chain());
                Ok(quote! { #at #builder.jmp(::ferisc::isa::Cond::Always, #target) #chain; })
            }
            Expr::Return(node) => {
                if let Some(value) = &node.expr {
                    return error(value, "a ferisc function returns nothing");
                }
                let (at, chain, exit) = (self.at(expr), mods.chain(), &self.exit);
                Ok(quote! { #at #builder.jmp(::ferisc::isa::Cond::Always, #exit) #chain; })
            }
            Expr::Assign(node) => {
                let at = self.at(expr);
                let chain = mods.chain();
                let Some(dest) = register(&node.left) else {
                    return error(
                        &node.left,
                        "only registers can be assigned: x, y, pins, pc, isr, osr",
                    );
                };
                // `!r` and `reverse(r)` of a register are the two `mov` operations.
                let (op, source) = match &*node.right {
                    Expr::Unary(unary)
                        if matches!(unary.op, UnOp::Not(_)) && register(&unary.expr).is_some() =>
                    {
                        ("Invert", Some(&*unary.expr))
                    }
                    Expr::Call(call)
                        if call_name(call).as_deref() == Some("reverse")
                            && call.args.len() == 1 =>
                    {
                        ("Reverse", Some(&call.args[0]))
                    }
                    other if register(other).is_some() => ("None", Some(other)),
                    _ => ("None", None),
                };
                match source {
                    Some(source) => {
                        let dest = variant(
                            "MovDest",
                            &dest,
                            MOV_DESTS,
                            &node.left,
                            "assigned from a register",
                        )?;
                        let source = operand("MovSource", source, MOV_SOURCES, "a `mov` source")?;
                        let op = format_ident!("{op}");
                        Ok(
                            quote! { #at #builder.mov(#dest, ::ferisc::isa::MovOp::#op, #source) #chain; },
                        )
                    }
                    None if mentions_register(node.right.to_token_stream()) => error(
                        &node.right,
                        "the state machine cannot compute this: a register takes a build-time value, \
                         another register, `!register` or `reverse(register)`",
                    ),
                    None if dest == "x" || dest == "y" => {
                        let dest = variant("SetDest", &dest, SET_DESTS, &node.left, "set")?;
                        let value = &node.right;
                        Ok(quote! { #at #builder.set(#dest, #value) #chain; })
                    }
                    None => error(
                        &node.left,
                        format!(
                            "`{dest}` cannot take a build-time value this way; write `set({dest}, n)` for the \
                             SET pin group, or assign a register"
                        ),
                    ),
                }
            }
            Expr::Call(_) | Expr::MethodCall(_) | Expr::Paren(_) => {
                let mut base = mods.methods(expr)?;
                while let Expr::Paren(paren) = base {
                    base = mods.methods(&paren.expr)?;
                }
                match base {
                    Expr::Call(call) => self.call(call, expr, mods),
                    Expr::Assign(_) => self.expr(base, mods, false),
                    // `pull().something`: let Rust report the unknown method
                    // on `Step`, which also lets an editor complete it.
                    Expr::MethodCall(call) if builtin_chain(&call.receiver) => {
                        let method = &call.method;
                        Ok(
                            quote!(let _ = |__ferisc_step: ::ferisc::builtins::Step| __ferisc_step.#method();),
                        )
                    }
                    _ => error(expr, "not a ferisc statement"),
                }
            }
            // `pull().noblo` while typing: the same, for an editor to complete.
            Expr::Field(field) if builtin_chain(&field.base) => {
                let member = &field.member;
                Ok(quote!(let _ = |__ferisc_step: ::ferisc::builtins::Step| __ferisc_step.#member;))
            }
            Expr::Macro(node) => {
                no_mods(&mods, "a Rust macro")?;
                Ok(quote!(#node;))
            }
            _ => error(expr, "not a ferisc statement"),
        }
    }

    fn target(&self, label: Option<&Lifetime>, continues: bool, at: &Expr) -> syn::Result<Ident> {
        let keyword = if continues { "continue" } else { "break" };
        for frame in self.frames.iter().rev() {
            let matches = match label {
                Some(label) => frame.name.as_deref() == Some(&label.ident.to_string()),
                // Without a label, blocks are transparent.
                None => frame.next.is_some() || frame.unrolled,
            };
            if !matches {
                continue;
            }
            if frame.unrolled {
                return error(
                    at,
                    format!("`{keyword}` cannot target a loop that is unrolled at build time"),
                );
            }
            return match (continues, &frame.next) {
                (false, _) => Ok(frame.end.clone()),
                (true, Some(next)) => Ok(next.clone()),
                (true, None) => error(at, "`continue` needs a loop, this label names a block"),
            };
        }
        error(at, format!("`{keyword}` outside of a loop"))
    }

    /// One instruction, or a call to a fragment.
    fn call(&mut self, call: &ExprCall, whole: &Expr, mods: Mods) -> syn::Result<TokenStream> {
        let builder = &self.builder;
        let at = self.at(whole);
        let chain = mods.chain();
        let name = call_name(call);
        let args: Vec<&Expr> = call.args.iter().collect();
        let arity = |n: usize, usage: &str| match args.len() == n {
            true => Ok(()),
            false => error(call, format!("expected `{usage}`")),
        };
        let name = name.as_deref().unwrap_or("");
        if mods.flags() && !matches!(name, "push" | "pull") {
            return error(
                whole,
                "`if_full`, `if_empty` and `noblock` belong to `push()` and `pull()`",
            );
        }
        let code = match name {
            "set" => {
                arity(2, "set(destination, value)")?;
                let dest = operand("SetDest", args[0], SET_DESTS, "a `set` destination")?;
                let value = args[1];
                quote!(#builder.set(#dest, #value))
            }
            "shift_out" => {
                arity(2, "shift_out(destination, bits)")?;
                let dest = operand("OutDest", args[0], OUT_DESTS, "a `shift_out` destination")?;
                let count = args[1];
                quote!(#builder.out(#dest, #count))
            }
            "shift_in" => {
                arity(2, "shift_in(source, bits)")?;
                let source = operand("InSource", args[0], IN_SOURCES, "a `shift_in` source")?;
                let count = args[1];
                quote!(#builder.input(#source, #count))
            }
            "push" => {
                arity(0, "push()")?;
                if mods.if_empty {
                    return error(
                        whole,
                        "`push()` takes `.if_full()`; `.if_empty()` is for `pull()`",
                    );
                }
                let (if_full, block) = (mods.if_full, !mods.noblock);
                quote!(#builder.push(#if_full, #block))
            }
            "pull" => {
                arity(0, "pull()")?;
                if mods.if_full {
                    return error(
                        whole,
                        "`pull()` takes `.if_empty()`; `.if_full()` is for `push()`",
                    );
                }
                let (if_empty, block) = (mods.if_empty, !mods.noblock);
                quote!(#builder.pull(#if_empty, #block))
            }
            "wait" => {
                arity(1, "wait(pin(n) == level)")?;
                let (polarity, source, index) = wait_condition(args[0])?;
                quote!(#builder.wait(#polarity, #source, #index))
            }
            "irq_set" | "irq_clear" => {
                arity(1, &format!("{name}(flag)"))?;
                let (clear, index) = (name == "irq_clear", args[0]);
                quote!(#builder.irq(#clear, #index))
            }
            "nop" => {
                arity(0, "nop()")?;
                quote!(#builder.nop())
            }
            "place" => {
                arity(1, "place(address)")?;
                if !mods.is_empty() {
                    return error(
                        whole,
                        "`place` is not an instruction: it takes no `side` or `delay`",
                    );
                }
                let address = args[0];
                return Ok(quote! { #at #builder.place(#address); });
            }
            "dec" | "jmp_pin" | "osr_empty" => {
                return error(
                    call,
                    format!("`{name}` is a condition: use it in `if`, `while` or `for`"),
                );
            }
            "reverse" | "pin" | "gpio" => {
                return error(call, format!("`{name}(..)` is not a statement"));
            }
            "out" | "in_" | "irq" => {
                let new = match name {
                    "out" => "shift_out",
                    "in_" => "shift_in",
                    _ => "irq_set",
                };
                let hint = if name == "irq" {
                    "; `irq(n)` names a flag in `wait(irq(n))`"
                } else {
                    ""
                };
                return error(&call.func, format!("`{name}` is now `{new}`{hint}"));
            }
            _ => {
                if !mods.is_empty() {
                    return error(
                        whole,
                        "`side` and `delay` apply to one instruction, not to a fragment",
                    );
                }
                return Ok(quote! { ::ferisc::Fragment::emit(#call, #builder); });
            }
        };
        Ok(quote! { #at #code #chain; })
    }

    fn loop_(&mut self, node: &ExprLoop, mods: Mods, last: bool) -> syn::Result<TokenStream> {
        let builder = self.builder.clone();
        let name = node
            .label
            .as_ref()
            .map(|label| label.name.ident.to_string());
        let (top, end) = (self.label(), self.label());
        let mut breaks = Breaks {
            name: name.as_deref(),
            depth: 0,
            found: false,
        };
        breaks.visit_block(&node.body);
        // The last loop of a program costs nothing: the hardware wraps from
        // its last instruction to its first.
        let wraps = last && mods.is_empty() && !breaks.found;
        self.frames.push(Frame {
            name: name.clone(),
            end: end.clone(),
            next: Some(top.clone()),
            unrolled: false,
        });
        let body = self.block(&node.body);
        self.frames.pop();
        let export = name.map(|name| quote!(#builder.name(#top, #name);));
        if wraps {
            return Ok(quote! {
                let #end = #builder.label();
                #builder.wrap_target();
                let #top = #builder.here();
                #export
                #body
                #builder.wrap();
                #builder.bind(#end);
            });
        }
        let (at, chain) = (
            self.at_span(quote!(loop), node.loop_token.span),
            mods.chain(),
        );
        Ok(quote! {
            let #end = #builder.label();
            let #top = #builder.here();
            #export
            #body
            #at
            #builder.jmp(::ferisc::isa::Cond::Always, #top) #chain .synthetic();
            #builder.bind(#end);
        })
    }

    fn while_(&mut self, node: &ExprWhile, mods: Mods) -> syn::Result<TokenStream> {
        let builder = self.builder.clone();
        let name = node
            .label
            .as_ref()
            .map(|label| label.name.ident.to_string());
        // `while { body; condition } {}` tests after the body.
        let do_while = match &*node.cond {
            Expr::Block(ExprBlock {
                label: None, block, ..
            }) if node.body.stmts.is_empty() => match block.stmts.split_last() {
                Some((Stmt::Expr(test, None), stmts)) => Some((stmts, test)),
                _ => {
                    return error(
                        &node.cond,
                        "the block must end with the condition, without `;`",
                    );
                }
            },
            _ => None,
        };
        let test = do_while.map_or(&*node.cond, |(_, test)| test);
        let Some(mut condition) = condition(test)? else {
            if do_while.is_some() {
                return error(
                    test,
                    format!("a hardware condition is needed here; {CONDITIONS}"),
                );
            }
            if !mods.is_empty() {
                return error(
                    &node.cond,
                    "`side` and `delay` apply to a jump, and this loop is unrolled at build time",
                );
            }
            self.frames.push(Frame {
                name,
                end: self.exit.clone(),
                next: None,
                unrolled: true,
            });
            let body = self.block(&node.body);
            self.frames.pop();
            let (label, test) = (&node.label, &node.cond);
            return Ok(quote!(#label while #test #body));
        };
        if let Some(side) = mods.side {
            Mods::set(&mut condition.mods.side, side, "side")?;
        }
        if let Some(delay) = mods.delay {
            Mods::set(&mut condition.mods.delay, delay, "delay")?;
        }
        let (top, check, end) = (self.label(), self.label(), self.label());
        let next = if do_while.is_some() || !condition.negated {
            check.clone()
        } else {
            top.clone()
        };
        self.frames.push(Frame {
            name: name.clone(),
            end: end.clone(),
            next: Some(next),
            unrolled: false,
        });
        let body = match do_while {
            Some((stmts, _)) => {
                let code = self.stmts(stmts, false);
                quote!({ #code })
            }
            None => self.block(&node.body),
        };
        self.frames.pop();
        let at = self.at_span(quote!(while #test), syn::spanned::Spanned::span(test));
        let (cond, chain, side) = (
            &condition.cond,
            condition.mods.chain(),
            condition.mods.side_chain(),
        );
        let export = name.map(|name| quote!(#builder.name(#top, #name);));
        let always = quote!(::ferisc::isa::Cond::Always);
        let labels = quote! {
            let #top = #builder.label();
            let #check = #builder.label();
            let #end = #builder.label();
        };
        Ok(match (do_while.is_some(), condition.negated) {
            (true, false) => quote! {
                #labels
                #builder.bind(#top); #export
                #body
                #builder.bind(#check);
                #at #builder.jmp(#cond, #top) #chain;
                #builder.bind(#end);
            },
            (true, true) => quote! {
                #labels
                #builder.bind(#top); #export
                #body
                #builder.bind(#check);
                #at #builder.jmp(#cond, #end) #chain;
                #builder.jmp(#always, #top) #side .synthetic();
                #builder.bind(#end);
            },
            (false, false) => quote! {
                #labels
                #at #builder.jmp(#always, #check) #side .synthetic();
                #builder.bind(#top); #export
                #body
                #builder.bind(#check);
                #at #builder.jmp(#cond, #top) #chain;
                #builder.bind(#end);
            },
            (false, true) => quote! {
                #labels
                #builder.bind(#check);
                #builder.bind(#top); #export
                #at #builder.jmp(#cond, #end) #chain;
                #body
                #at #builder.jmp(#always, #top) #side .synthetic();
                #builder.bind(#end);
            },
        })
    }

    fn for_(&mut self, node: &ExprForLoop, mods: Mods) -> syn::Result<TokenStream> {
        let builder = self.builder.clone();
        let name = node
            .label
            .as_ref()
            .map(|label| label.name.ident.to_string());
        // `for _ in 0..=x` is the hardware's counted loop: body, then `jmp x--`.
        let counter = match &*node.expr {
            Expr::Range(range) => {
                let end = range.end.as_deref().and_then(register);
                let from_zero = range.start.as_deref().is_some_and(is_zero);
                match (end.as_deref(), &range.limits) {
                    (Some(reg @ ("x" | "y")), RangeLimits::Closed(_)) if from_zero => {
                        Some(reg.to_string())
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        let Some(counter) = counter else {
            if mentions_register(node.expr.to_token_stream()) {
                return error(
                    &node.expr,
                    "the hardware loop is `for _ in 0..=x` (or `y`): it runs x + 1 times and leaves x at \
                     0xFFFF_FFFF; any other range must be a build-time value",
                );
            }
            if !mods.is_empty() {
                return error(
                    &node.expr,
                    "`side` and `delay` apply to a jump, and this loop is unrolled at build time",
                );
            }
            self.frames.push(Frame {
                name,
                end: self.exit.clone(),
                next: None,
                unrolled: true,
            });
            let body = self.block(&node.body);
            self.frames.pop();
            let (label, pat, range) = (&node.label, &node.pat, &node.expr);
            return Ok(quote!(#label for #pat in #range #body));
        };
        if !matches!(&*node.pat, Pat::Wild(_)) {
            return error(
                &node.pat,
                "the counter lives on the chip and has no build-time value: write `for _ in ...`",
            );
        }
        let (top, check, end) = (self.label(), self.label(), self.label());
        self.frames.push(Frame {
            name: name.clone(),
            end: end.clone(),
            next: Some(check.clone()),
            unrolled: false,
        });
        let body = self.block(&node.body);
        self.frames.pop();
        let range = &node.expr;
        let at = self.at_span(quote!(for _ in #range), syn::spanned::Spanned::span(range));
        let cond = cond(if counter == "x" { "XDec" } else { "YDec" });
        let chain = mods.chain();
        let export = name.map(|name| quote!(#builder.name(#top, #name);));
        Ok(quote! {
            let #check = #builder.label();
            let #end = #builder.label();
            let #top = #builder.here();
            #export
            #body
            #builder.bind(#check);
            #at #builder.jmp(#cond, #top) #chain;
            #builder.bind(#end);
        })
    }

    /// The jump a block consisting of a lone `break`, `continue` or `return` stands for.
    fn lone_jump(&self, block: &Block) -> syn::Result<Option<Ident>> {
        let [Stmt::Expr(expr, _)] = block.stmts.as_slice() else {
            return Ok(None);
        };
        Ok(Some(match expr {
            Expr::Break(node) if node.attrs.is_empty() && node.expr.is_none() => {
                self.target(node.label.as_ref(), false, expr)?
            }
            Expr::Continue(node) if node.attrs.is_empty() => {
                self.target(node.label.as_ref(), true, expr)?
            }
            Expr::Return(node) if node.attrs.is_empty() && node.expr.is_none() => self.exit.clone(),
            _ => return Ok(None),
        }))
    }

    fn if_(&mut self, node: &ExprIf) -> syn::Result<TokenStream> {
        let builder = self.builder.clone();
        // `else if ..` is an `else` block holding that `if`.
        let otherwise = node.else_branch.as_ref().map(|(_, expr)| match &**expr {
            Expr::Block(ExprBlock {
                label: None, block, ..
            }) => block.clone(),
            other => Block {
                brace_token: Default::default(),
                stmts: vec![Stmt::Expr(other.clone(), None)],
            },
        });
        let Some(condition) = condition(&node.cond)? else {
            let then = self.block(&node.then_branch);
            let otherwise = match &otherwise {
                Some(block) => {
                    let code = self.block(block);
                    Some(quote!(else #code))
                }
                None => None,
            };
            let test = &node.cond;
            return Ok(quote!(if #test #then #otherwise));
        };
        let empty = Block {
            brace_token: Default::default(),
            stmts: Vec::new(),
        };
        let otherwise = otherwise.unwrap_or_else(|| empty.clone());
        // The hardware jumps when its condition holds; a negated test swaps the branches.
        let (taken, fallthrough) = match condition.negated {
            false => (&node.then_branch, &otherwise),
            true => (&otherwise, &node.then_branch),
        };
        let test = &node.cond;
        let at = self.at_span(quote!(if #test), syn::spanned::Spanned::span(test));
        let (cond, chain, side) = (
            &condition.cond,
            condition.mods.chain(),
            condition.mods.side_chain(),
        );
        if let Some(target) = self.lone_jump(taken)? {
            let fallthrough = self.block(fallthrough);
            return Ok(quote! {
                #at #builder.jmp(#cond, #target) #chain;
                #fallthrough
            });
        }
        let (then, end) = (self.label(), self.label());
        let fallthrough = self.block(fallthrough);
        let taken = self.block(taken);
        Ok(quote! {
            let #then = #builder.label();
            let #end = #builder.label();
            #at #builder.jmp(#cond, #then) #chain;
            #fallthrough
            #at #builder.jmp(::ferisc::isa::Cond::Always, #end) #side .synthetic();
            #builder.bind(#then);
            #taken
            #builder.bind(#end);
        })
    }

    fn match_(&mut self, node: &ExprMatch) -> syn::Result<TokenStream> {
        if mentions_register(node.expr.to_token_stream()) {
            return error(
                &node.expr,
                "`match` picks an arm at build time and cannot look at a register",
            );
        }
        let mut arms = TokenStream::new();
        for arm in &node.arms {
            let body = match &*arm.body {
                Expr::Block(ExprBlock {
                    label: None, block, ..
                }) => self.block(block),
                other => {
                    let code = self.stmts(&[Stmt::Expr(other.clone(), None)], false);
                    quote!({ #code })
                }
            };
            // The pattern includes its `if` guard.
            let pat = &arm.pat;
            arms.extend(quote!(#pat => #body,));
        }
        let scrutinee = &node.expr;
        Ok(quote!(match #scrutinee { #arms }))
    }
}

/// `wait` argument: `pin(n)`, `gpio(n)` or `irq(n)`, optionally `!`-negated or compared to a level,
/// or `deadline()`.
fn wait_condition(expr: &Expr) -> syn::Result<(TokenStream, TokenStream, TokenStream)> {
    let usage = "expected `pin(n)`, `gpio(n)` or `irq(n)`, alone, negated with `!`, or compared with `== level`, or `deadline()`";
    let source = |expr: &Expr| -> syn::Result<(TokenStream, TokenStream)> {
        let mut inner = expr;
        while let Expr::Paren(paren) = inner {
            inner = &paren.expr;
        }
        let Expr::Call(call) = inner else {
            return error(expr, usage);
        };
        let source = match (call_name(call).as_deref(), call.args.len()) {
            (Some("pin"), 1) => "Pin",
            (Some("gpio"), 1) => "Gpio",
            (Some("irq"), 1) => "Irq",
            _ => return error(expr, usage),
        };
        let source = format_ident!("{source}");
        Ok((
            quote!(::ferisc::isa::WaitSource::#source),
            call.args[0].to_token_stream(),
        ))
    };
    let mut inner = expr;
    while let Expr::Paren(paren) = inner {
        inner = &paren.expr;
    }
    match inner {
        Expr::Call(call) if call_name(call).as_deref() == Some("deadline") && call.args.is_empty() => {
            Ok((quote!(1u8), quote!(::ferisc::isa::WaitSource::Time), quote!(0u8)))
        }
        Expr::Unary(unary) if matches!(unary.op, UnOp::Not(_)) => {
            let (source, index) = source(&unary.expr)?;
            Ok((quote!(0u8), source, index))
        }
        Expr::Binary(binary) if matches!(binary.op, BinOp::Eq(_)) => {
            let (source, index) = source(&binary.left)?;
            Ok((binary.right.to_token_stream(), source, index))
        }
        other => {
            let (source, index) = source(other)?;
            Ok((quote!(1u8), source, index))
        }
    }
}
