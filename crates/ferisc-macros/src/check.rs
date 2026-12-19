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
    /// An array (`[a, b]`), for the `assert!`s of programs.
    List(Vec<Val>),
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
    /// Parameters have values: an `assert!` the check cannot decide gives
    /// up, and a failing one rejects the values (`rejected`).
    sweep: bool,
    rejected: bool,
    /// An operand (delay, side value...) was unknown and given a stand-in:
    /// the layout holds, the timing does not.
    stand_ins: bool,
    /// The items of the program's file.
    file: std::rc::Rc<FileItems>,
}

/// Errors of a `#[program]` whose layout is known at compile time. Empty
/// when the program builds, or when the check cannot tell.
pub fn program(name: &syn::Ident, side_set: Option<&Expr>, body: TokenStream) -> Vec<syn::Error> {
    let _call = Call;
    if mentions(&body, "compile_error") {
        return Vec::new(); // the macro already reported a problem
    }
    let Ok(block) = syn::parse2::<Block>(quote::quote!({ #body })) else {
        return Vec::new();
    };
    let mut machine = Machine::new(HashMap::new(), false);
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

/// What a program can use from the file it is written in.
#[derive(Clone, Default)]
struct FileItems {
    /// Top-level `const`s, evaluated.
    consts: HashMap<String, Val>,
    /// `#[fragment]` functions: parameter names and lowered body, as text
    /// (tokens hold handles that only live through one macro call).
    fragments: HashMap<String, (Vec<String>, String)>,
}

thread_local! {
    /// The items of each source file, read again when it changes (a
    /// rust-analyzer server lives across edits).
    static FILE_ITEMS: std::cell::RefCell<HashMap<std::path::PathBuf, (Option<std::time::SystemTime>, std::rc::Rc<FileItems>)>> =
        std::cell::RefCell::new(HashMap::new());
}

thread_local! {
    /// Fragment bodies parsed during this macro call (see [`Call`]).
    static PARSED: std::cell::RefCell<HashMap<String, std::rc::Rc<Block>>> =
        std::cell::RefCell::new(HashMap::new());
}

/// Held through each check: parsed tokens are only valid within the macro
/// call that made them, so they are dropped when it ends.
struct Call;
impl Drop for Call {
    fn drop(&mut self) {
        PARSED.with(|parsed| parsed.borrow_mut().clear());
    }
}

/// The top-level `const`s and `#[fragment]`s of the file the macro is
/// expanding in, so that `side(LOW)` with `const LOW: u8 = 0b00;` beside the
/// program is known, and a fragment call can be followed. Any change to that
/// file expands the macro again, so they cannot be stale.
fn file_items() -> std::rc::Rc<FileItems> {
    if !proc_macro::is_available() {
        return Default::default();
    }
    let Some(path) = proc_macro::Span::call_site().local_file() else {
        return Default::default();
    };
    let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    FILE_ITEMS.with(|cache| {
        let mut cache = cache.borrow_mut();
        match cache.get(&path) {
            Some((when, items)) if modified.is_some() && *when == modified => items.clone(),
            _ => {
                let items = std::rc::Rc::new(read_file_items(&path));
                cache.insert(path, (modified, items.clone()));
                items
            }
        }
    })
}

fn read_file_items(path: &std::path::Path) -> FileItems {
    let mut items = FileItems::default();
    let Ok(file) = std::fs::read_to_string(path)
        .map_err(drop)
        .and_then(|text| syn::parse_file(&text).map_err(drop))
    else {
        return items;
    };
    for item in &file.items {
        // An item under `#[cfg]` may not be the one compiled.
        let attrs = match item {
            syn::Item::Const(item) => &item.attrs,
            syn::Item::Fn(item) => &item.attrs,
            _ => continue,
        };
        if attrs.iter().any(|a| a.path().is_ident("cfg")) {
            continue;
        }
        match item {
            syn::Item::Const(item) => {
                // Parameters are lowercase: they can never be shadowed.
                if !item
                    .ident
                    .to_string()
                    .starts_with(|c: char| c.is_ascii_uppercase())
                {
                    continue;
                }
                let mut machine = Machine::bare(std::rc::Rc::new(items.clone()), false);
                let value = machine.eval(&item.expr).unwrap_or(Val::Unknown);
                let value = match (value, &*item.ty) {
                    (Val::Int(n), syn::Type::Path(ty)) => match ty.path.get_ident() {
                        Some(ty) => cast(n, &ty.to_string()).map_or(Val::Unknown, Val::Int),
                        None => Val::Unknown,
                    },
                    (Val::Bool(b), _) => Val::Bool(b),
                    _ => Val::Unknown,
                };
                items.consts.insert(item.ident.to_string(), value);
            }
            syn::Item::Fn(function)
                if function.attrs.iter().any(|a| a.path().is_ident("fragment")) =>
            {
                let mut names = Vec::new();
                for input in &function.sig.inputs {
                    match input {
                        syn::FnArg::Typed(typed) => match &*typed.pat {
                            Pat::Ident(ident) => names.push(ident.ident.to_string()),
                            _ => names.clear(),
                        },
                        syn::FnArg::Receiver(_) => names.clear(),
                    }
                }
                if names.len() != function.sig.inputs.len() {
                    continue;
                }
                let body = crate::compile::body(&function.block.stmts, false);
                if mentions(&body, "compile_error") {
                    continue;
                }
                items.fragments.insert(
                    function.sig.ident.to_string(),
                    (names, format!("{{ {body} }}")),
                );
            }
            _ => {}
        }
    }
    items
}

impl Machine {
    fn new(params: HashMap<String, Val>, sweep: bool) -> Self {
        let mut machine = Machine::bare(file_items(), sweep);
        machine.scopes.push(params);
        machine
    }

    fn bare(file: std::rc::Rc<FileItems>, sweep: bool) -> Self {
        Machine {
            builder: Builder::new(0u8),
            scopes: vec![file.consts.clone()],
            file,
            contexts: Vec::new(),
            steps: 0,
            sweep,
            rejected: false,
            stand_ins: false,
        }
    }

    /// The side-set width, then the body: the program and the source of
    /// each instruction, `Ok(None)` when the values are rejected or the
    /// program cannot be built with them.
    fn build(
        &mut self,
        side_set: Option<&Expr>,
        block: &Block,
    ) -> Eval<Option<(ferisc_core::Program, Vec<&'static str>)>> {
        let side_set = match side_set {
            None => 0,
            Some(expr) => match self.eval(expr)? {
                Val::Int(n) => i64::try_from(n).map_err(|_| GiveUp)?,
                _ => return Err(GiveUp),
            },
        };
        self.builder = Builder::new(side_set);
        match self.block(block) {
            Ok(_) => {}
            Err(GiveUp) if self.rejected => return Ok(None),
            Err(give_up) => return Err(give_up),
        }
        let builder = std::mem::replace(&mut self.builder, Builder::new(0u8));
        Ok(builder.finish_with_sources().ok())
    }

    /// An integer list (`[a, b, c]`) of the contract.
    fn steps(&mut self, expr: Option<&Expr>) -> Eval<Vec<u32>> {
        let Some(expr) = expr else {
            return Ok(Vec::new());
        };
        let Expr::Array(array) = expr else {
            return Err(GiveUp);
        };
        let mut steps = Vec::new();
        for element in &array.elems {
            match self.eval(element)? {
                Val::Int(n) => steps.extend(u32::try_from(n).ok()),
                _ => return Err(GiveUp),
            }
        }
        Ok(steps)
    }
}

/// Values tried for each integer parameter, by number of parameters: every
/// value up to 255 for one, up to 63 for two, up to 15 for three, up to 7
/// for more (a delay holds at most 31; larger values go into counted
/// loops, which the walk treats alike).
/// The values each parameter is swept over: those an `assert!` of the body
/// names for it (`(1..=32).contains(&steps)`, `[1, 2, 4].contains(&width)`),
/// else every value up to 255 for a single parameter, 63 for two, 15 for
/// three and 7 for more; `None` for a parameter of another type.
fn sweep_lists(params: &[crate::Param], block: &Block) -> Option<Vec<(String, Vec<Val>)>> {
    struct Bounds(HashMap<String, Vec<i128>>);
    impl<'ast> syn::visit::Visit<'ast> for Bounds {
        // The conditions of `assert!`s are tokens to `syn`: parse them.
        fn visit_macro(&mut self, mac: &'ast syn::Macro) {
            if mac.path.is_ident("assert") {
                let parser = syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated;
                if let Ok(args) = mac.parse_body_with(parser)
                    && let Some(condition) = args.first()
                {
                    syn::visit::Visit::visit_expr(self, condition);
                }
            }
        }
        fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
            syn::visit::visit_expr_method_call(self, call);
            if call.method != "contains" || call.args.len() != 1 {
                return;
            }
            let Expr::Reference(arg) = &call.args[0] else {
                return;
            };
            let Expr::Path(path) = &*arg.expr else { return };
            let Some(name) = path.path.get_ident() else {
                return;
            };
            let literal = |expr: &Expr| match expr {
                Expr::Lit(syn::ExprLit {
                    lit: Lit::Int(int), ..
                }) => int.base10_parse::<i128>().ok(),
                _ => None,
            };
            let values: Vec<i128> = if let Some(range) = range_of(&call.receiver) {
                let (Some(low), Some(high)) = (
                    range.start.as_deref().and_then(literal),
                    range.end.as_deref().and_then(literal),
                ) else {
                    return;
                };
                let high = if matches!(range.limits, RangeLimits::Closed(_)) {
                    high
                } else {
                    high - 1
                };
                (low..=high.min(low + 4096)).collect()
            } else if let Expr::Array(array) = &*call.receiver {
                match array.elems.iter().map(literal).collect::<Option<Vec<_>>>() {
                    Some(values) => values,
                    None => return,
                }
            } else {
                return;
            };
            self.narrow(name.to_string(), values);
        }
        // `p <= 3`, `p < 128`.
        fn visit_expr_binary(&mut self, binary: &'ast syn::ExprBinary) {
            syn::visit::visit_expr_binary(self, binary);
            let (
                Expr::Path(path),
                Expr::Lit(syn::ExprLit {
                    lit: Lit::Int(int), ..
                }),
            ) = (&*binary.left, &*binary.right)
            else {
                return;
            };
            let (Some(name), Ok(bound)) = (path.path.get_ident(), int.base10_parse::<i128>())
            else {
                return;
            };
            let high = match binary.op {
                BinOp::Le(_) => bound,
                BinOp::Lt(_) => bound - 1,
                _ => return,
            };
            self.narrow(name.to_string(), (0..=high.min(4096)).collect());
        }
    }
    impl Bounds {
        fn narrow(&mut self, name: String, values: Vec<i128>) {
            let entry = self.0.entry(name).or_insert_with(|| values.clone());
            entry.retain(|v| values.contains(v));
        }
    }
    let mut bounds = Bounds(HashMap::new());
    syn::visit::Visit::visit_block(&mut bounds, block);
    let free = params
        .iter()
        .filter(|p| {
            p.kind.as_deref() != Some("bool") && !bounds.0.contains_key(&p.name.to_string())
        })
        .count();
    let top: i128 = match free {
        0 | 1 => 255,
        2 => 63,
        3 => 15,
        _ => 7,
    };
    let mut lists = Vec::new();
    for param in params {
        let kind = param.kind.as_deref()?;
        let name = param.name.to_string();
        let values = if kind == "bool" {
            vec![Val::Bool(false), Val::Bool(true)]
        } else {
            let values = bounds
                .0
                .get(&name)
                .cloned()
                .unwrap_or_else(|| (0..=top).collect());
            values
                .into_iter()
                .filter(|&v| cast(v, kind) == Some(v))
                .map(Val::Int)
                .collect()
        };
        lists.push((name, values));
    }
    // At most 1,024 sets, to keep compiling fast: the longest list keeps
    // half of its values, evenly spread, its first and last among them,
    // until they fit. The program is still checked against its contract
    // each time it is built.
    while lists.iter().map(|(_, v)| v.len()).product::<usize>() > 1024 {
        let longest = &mut lists
            .iter_mut()
            .max_by_key(|(_, v)| v.len())
            .expect("a parameter")
            .1;
        if longest.len() <= 2 {
            break;
        }
        let keep = longest.len().div_ceil(2);
        let last = longest.len() - 1;
        *longest = (0..keep)
            .map(|i| longest[i * last / (keep - 1)].clone())
            .collect();
    }
    Some(lists)
}

/// Errors of a `#[program]` with a timing contract: the body is run for
/// every parameter value its `assert!`s accept (see [`sweep_lists`]), and
/// each program built is walked against the contract. A path that breaks
/// it is a compile error on its statements, for the first values that
/// show it. Empty when every program keeps the contract, or when the check
/// cannot tell (a parameter of another type, an unknown operand, a
/// fragment...): the program is then checked each time it is built.
pub fn timing(
    name: &syn::Ident,
    side_set: Option<&Expr>,
    body: TokenStream,
    params: &[crate::Param],
    spec: &crate::TimingSpec,
) -> Result<usize, Vec<syn::Error>> {
    let _call = Call;
    // rust-analyzer expands macros as you type: leave the sweep to cargo.
    if std::env::var_os("RUST_ANALYZER_INTERNALS_DO_NOT_USE").is_some() {
        return Ok(0);
    }
    match sweep(name, side_set, body, params, spec) {
        Sweep::Checked(n) => Ok(n),
        Sweep::Undecided => Ok(0),
        Sweep::Broken(errors) => Err(errors),
    }
}

enum Sweep {
    /// Every accepted parameter set keeps the contract: how many there were.
    Checked(usize),
    /// The check cannot tell.
    Undecided,
    Broken(Vec<syn::Error>),
}

fn sweep(
    name: &syn::Ident,
    side_set: Option<&Expr>,
    body: TokenStream,
    params: &[crate::Param],
    spec: &crate::TimingSpec,
) -> Sweep {
    if mentions(&body, "compile_error") {
        return Sweep::Undecided;
    }
    let Ok(block) = syn::parse2::<Block>(quote::quote!({ #body })) else {
        return Sweep::Undecided;
    };
    let Some(lists) = sweep_lists(params, &block) else {
        return Sweep::Undecided;
    };
    // Every combination, odometer style.
    let mut index = vec![0usize; lists.len()];
    let mut checked = 0usize;
    loop {
        let values: Vec<(String, Val)> = lists
            .iter()
            .zip(&index)
            .map(|((n, v), &i)| (n.clone(), v[i].clone()))
            .collect();
        let scope: HashMap<String, Val> = values.iter().cloned().collect();
        let mut machine = Machine::new(scope, true);
        let built = match machine.build(side_set, &block) {
            Ok(built) => built,
            Err(GiveUp) => return Sweep::Undecided,
        };
        if let Some((program, sources)) = built {
            if machine.stand_ins {
                return Sweep::Undecided;
            }
            // The contract sees integer and `bool` parameters as numbers.
            let numbers: HashMap<String, Val> = values
                .iter()
                .map(|(n, v)| {
                    (
                        n.clone(),
                        match v {
                            Val::Bool(b) => Val::Int(i128::from(*b)),
                            other => other.clone(),
                        },
                    )
                })
                .collect();
            let mut judge = Machine::new(numbers, true);
            let (Ok(steps), Ok(after_wait)) = (
                judge.steps(spec.steps.as_ref()),
                judge.steps(spec.after_wait.as_ref()),
            ) else {
                return Sweep::Undecided;
            };
            let contract = ferisc_core::timing::Contract::from_steps(
                steps,
                after_wait,
                spec.data_dependent,
                spec.computed_jump,
            );
            checked += 1;
            if let Err(refusal) = ferisc_core::timing::certify(&program, &contract) {
                let shown: Vec<String> = values
                    .iter()
                    .map(|(n, v)| match v {
                        Val::Int(i) => format!("{n} = {i}"),
                        Val::Bool(b) => format!("{n} = {b}"),
                        _ => n.clone(),
                    })
                    .collect();
                let with = if shown.is_empty() {
                    String::new()
                } else {
                    format!(" with {}", shown.join(", "))
                };
                let allowed = |set: &std::collections::BTreeSet<u32>| {
                    set.iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                return Sweep::Broken(refusal
                    .violations
                    .iter()
                    .map(|violation| {
                        // At the statement where the path ends (the late
                        // event), or where it starts.
                        let address = violation.path().last().copied().unwrap_or(0);
                        let source = sources.get(address).copied();
                        let span = source
                            .and_then(|src| machine.contexts.iter().find(|(c, _)| std::ptr::eq(*c, src)))
                            .map_or(name.span(), |(_, span)| *span);
                        syn::Error::new(
                            span,
                            format!(
                                "ferisc program `{name}` breaks its timing contract{with}: {} (steps = [{}], after_wait = [{}])",
                                violation.describe(&sources),
                                allowed(&contract.intervals),
                                allowed(&contract.after_wait),
                            ),
                        )
                    })
                    .collect());
            }
        }
        // Next combination.
        let mut digit = 0;
        loop {
            if digit == index.len() {
                return if checked > 0 {
                    Sweep::Checked(checked)
                } else {
                    Sweep::Undecided
                };
            }
            index[digit] += 1;
            if index[digit] < lists[digit].1.len() {
                break;
            }
            index[digit] = 0;
            digit += 1;
        }
    }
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

/// The range in `(a..=b)` or `a..b`, through parentheses.
fn range_of(expr: &Expr) -> Option<&syn::ExprRange> {
    match expr {
        Expr::Range(range) => Some(range),
        Expr::Paren(paren) => range_of(&paren.expr),
        Expr::Group(group) => range_of(&group.expr),
        _ => None,
    }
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
                // `assert!` and the like: they cannot add instructions, but
                // in a sweep an `assert!` rejects parameter values.
                Stmt::Macro(node) => self.assertion(&node.mac)?,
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
            Pat::Tuple(tuple) => match value {
                Val::List(items) if items.len() == tuple.elems.len() => {
                    for (pat, item) in tuple.elems.iter().zip(items) {
                        self.pattern(pat, item);
                    }
                }
                _ => {
                    for pat in &tuple.elems {
                        self.pattern(pat, Val::Unknown);
                    }
                }
            },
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
            Expr::Reference(node) if !uses_builder(&node.expr) => self.eval(&node.expr)?,
            // `(a..=b).contains(&n)`, as `assert!`s write parameter ranges.
            Expr::MethodCall(call)
                if call.method == "contains"
                    && call.args.len() == 1
                    && range_of(&call.receiver).is_some() =>
            {
                let range = range_of(&call.receiver).expect("a range");
                let int = |machine: &mut Machine, expr: &Option<Box<Expr>>| match expr {
                    Some(expr) => match machine.eval(expr)? {
                        Val::Int(n) => Ok(Some(n)),
                        _ => Err(GiveUp),
                    },
                    None => Ok(None),
                };
                let (low, high) = (int(self, &range.start)?, int(self, &range.end)?);
                match self.eval(&call.args[0])? {
                    Val::Int(n) => Val::Bool(
                        low.is_none_or(|low| n >= low)
                            && high.is_none_or(|high| match range.limits {
                                RangeLimits::Closed(_) => n <= high,
                                RangeLimits::HalfOpen(_) => n < high,
                            }),
                    ),
                    _ => Val::Unknown,
                }
            }
            Expr::Tuple(tuple) if !uses_builder(expr) => {
                let mut items = Vec::new();
                for item in &tuple.elems {
                    items.push(self.eval(item)?);
                }
                Val::List(items)
            }
            Expr::Array(array) if !uses_builder(expr) => {
                let mut items = Vec::new();
                for item in &array.elems {
                    items.push(self.eval(item)?);
                }
                Val::List(items)
            }
            // `[1, 2, 4].contains(&n)`.
            Expr::MethodCall(call)
                if call.method == "contains"
                    && call.args.len() == 1
                    && matches!(&*call.receiver, Expr::Array(_)) =>
            {
                let Val::List(items) = self.eval(&call.receiver)? else {
                    return Err(GiveUp);
                };
                let Val::Int(n) = self.eval(&call.args[0])? else {
                    return Ok(Val::Unknown);
                };
                if items.iter().any(|item| !matches!(item, Val::Int(_))) {
                    Val::Unknown
                } else {
                    Val::Bool(
                        items
                            .iter()
                            .any(|item| matches!(item, Val::Int(m) if *m == n)),
                    )
                }
            }
            // `[a, b].iter().all(|t| ..)` and `.any(..)`.
            Expr::MethodCall(call)
                if (call.method == "all" || call.method == "any")
                    && call.args.len() == 1
                    && matches!(&*call.receiver, Expr::MethodCall(inner) if inner.method == "iter" && inner.args.is_empty() && matches!(&*inner.receiver, Expr::Array(_))) =>
            {
                let Expr::MethodCall(inner) = &*call.receiver else {
                    unreachable!()
                };
                let Val::List(items) = self.eval(&inner.receiver)? else {
                    return Err(GiveUp);
                };
                let Expr::Closure(closure) = &call.args[0] else {
                    return Err(GiveUp);
                };
                if closure.inputs.len() != 1 {
                    return Err(GiveUp);
                }
                let all = call.method == "all";
                let mut answer = Val::Bool(all);
                for item in items {
                    self.scopes.push(HashMap::new());
                    self.pattern(&closure.inputs[0], item);
                    let value = self.eval(&closure.body);
                    self.scopes.pop();
                    match value? {
                        Val::Bool(b) if b != all => {
                            answer = Val::Bool(b);
                            break;
                        }
                        Val::Bool(_) => {}
                        _ => answer = Val::Unknown,
                    }
                }
                answer
            }
            // Integer methods the `assert!`s of programs use.
            Expr::MethodCall(call)
                if call.args.len() <= 1
                    && [
                        "is_multiple_of",
                        "is_power_of_two",
                        "min",
                        "max",
                        "trailing_zeros",
                        "count_ones",
                    ]
                    .contains(&call.method.to_string().as_str())
                    && !uses_builder(&call.receiver) =>
            {
                let receiver = self.eval(&call.receiver)?;
                let arg = match call.args.first() {
                    Some(arg) => Some(self.eval(arg)?),
                    None => None,
                };
                match (call.method.to_string().as_str(), receiver, arg) {
                    ("is_multiple_of", Val::Int(n), Some(Val::Int(k))) => {
                        Val::Bool(if k == 0 { n == 0 } else { n % k == 0 })
                    }
                    ("is_power_of_two", Val::Int(n), None) => Val::Bool(n > 0 && n & (n - 1) == 0),
                    // Only for the positive values programs take.
                    ("trailing_zeros", Val::Int(n), None) if n > 0 => {
                        Val::Int(i128::from(n.trailing_zeros()))
                    }
                    ("count_ones", Val::Int(n), None) if n >= 0 => {
                        Val::Int(i128::from(n.count_ones()))
                    }
                    ("min", Val::Int(a), Some(Val::Int(b))) => Val::Int(a.min(b)),
                    ("max", Val::Int(a), Some(Val::Int(b))) => Val::Int(a.max(b)),
                    _ => Val::Unknown,
                }
            }
            // `u32::from(n)` and the like.
            Expr::Call(call)
                if call.args.len() == 1
                    && matches!(&*call.func, Expr::Path(path) if path.path.segments.len() == 2
                        && path.path.segments[1].ident == "from"
                        && cast(0, &path.path.segments[0].ident.to_string()).is_some()) =>
            {
                let Expr::Path(path) = &*call.func else {
                    unreachable!()
                };
                match self.eval(&call.args[0])? {
                    Val::Int(n) => cast(n, &path.path.segments[0].ident.to_string())
                        .map_or(Val::Unknown, Val::Int),
                    Val::Bool(b) => Val::Int(i128::from(b)),
                    _ => Val::Unknown,
                }
            }
            Expr::MethodCall(_) => self.method_chain(expr)?,
            // `::ferisc::Fragment::emit(fragment(args), builder)` with a
            // fragment of the same file: its instructions, inline.
            Expr::Call(call)
                if call.args.len() == 2
                    && matches!(&*call.func, Expr::Path(path) if path.path.segments.len() >= 2
                        && path.path.segments.iter().rev().nth(1).is_some_and(|s| s.ident == "Fragment")
                        && path.path.segments.last().is_some_and(|s| s.ident == "emit")) =>
            {
                let Expr::Call(inner) = &call.args[0] else {
                    return Err(GiveUp);
                };
                let Expr::Path(path) = &*inner.func else {
                    return Err(GiveUp);
                };
                let Some(name) = path.path.get_ident() else {
                    return Err(GiveUp);
                };
                let Some((names, body)) = self.file.fragments.get(&name.to_string()).cloned()
                else {
                    return Err(GiveUp);
                };
                if names.len() != inner.args.len() {
                    return Err(GiveUp);
                }
                let mut scope = HashMap::new();
                for (name, arg) in names.into_iter().zip(&inner.args) {
                    let value = self.eval(arg)?;
                    scope.insert(name, value);
                }
                let block = PARSED.with(|parsed| -> Eval<std::rc::Rc<Block>> {
                    let mut parsed = parsed.borrow_mut();
                    if let Some(block) = parsed.get(&body) {
                        return Ok(block.clone());
                    }
                    let block =
                        std::rc::Rc::new(syn::parse_str::<Block>(&body).map_err(|_| GiveUp)?);
                    parsed.insert(body.clone(), block.clone());
                    Ok(block)
                })?;
                // The fragment sees its parameters and the file, not the caller.
                let outer =
                    std::mem::replace(&mut self.scopes, vec![self.file.consts.clone(), scope]);
                let result = self.block(&block);
                self.scopes = outer;
                result?;
                Val::Unit
            }
            // `::ferisc::Fragment::emit(..)`: instructions the check cannot see.
            _ if uses_builder(expr) => return Err(GiveUp),
            Expr::Macro(node) if node.mac.path.is_ident("matches") => self.matches(&node.mac)?,
            Expr::Macro(node) => {
                self.assertion(&node.mac)?;
                Val::Unit
            }
            _ => Val::Unknown,
        })
    }

    /// `matches!(n, 1 | 2 | 4)` on an integer.
    fn matches(&mut self, mac: &syn::Macro) -> Eval<Val> {
        let parser = |input: syn::parse::ParseStream| -> syn::Result<(Expr, Pat)> {
            let expr: Expr = input.parse()?;
            input.parse::<syn::Token![,]>()?;
            let pat = Pat::parse_multi_with_leading_vert(input)?;
            Ok((expr, pat))
        };
        let Ok((expr, pat)) = mac.parse_body_with(parser) else {
            return Err(GiveUp);
        };
        let Val::Int(n) = self.eval(&expr)? else {
            return Ok(Val::Unknown);
        };
        self.scopes.push(HashMap::new());
        let chosen = self.arm(&pat, n);
        self.scopes.pop();
        Ok(Val::Bool(chosen?))
    }

    /// `assert!(condition, ..)` in a sweep: a false condition rejects the
    /// parameter values; one the check cannot decide gives up.
    fn assertion(&mut self, mac: &syn::Macro) -> Eval<()> {
        if !self.sweep || !mac.path.is_ident("assert") {
            return Ok(());
        }
        let parser = syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated;
        let Ok(args) = mac.parse_body_with(parser) else {
            return Err(GiveUp);
        };
        let Some(condition) = args.first() else {
            return Err(GiveUp);
        };
        match self.eval(condition)? {
            Val::Bool(true) => Ok(()),
            Val::Bool(false) => {
                self.rejected = true;
                Err(GiveUp)
            }
            _ => Err(GiveUp),
        }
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
        // Only delays and side-set values change the timing: an unknown
        // operand elsewhere (a pin value, a bit count) does not.
        if mods.iter().any(|(m, values)| {
            (m == "side" || m == "delay") && values.iter().any(|v| matches!(v, Val::Unknown))
        }) {
            self.stand_ins = true;
        }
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
