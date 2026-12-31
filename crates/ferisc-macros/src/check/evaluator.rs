use super::builder_call::BuilderCall;
use super::give_up::{Eval, GiveUp};
use super::program_file::ProgramFile;
use super::scopes::Scopes;
use super::value::Value;
use crate::lower::BodyCompiler;
use crate::vocabulary::SourceTokens;
use ferisc_core::builder::Builder;
use proc_macro2::Span;
use quote::ToTokens;
use std::collections::HashMap;
use std::rc::Rc;
use syn::parse::{ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::{
    Arm, Block, Expr, ExprArray, ExprBinary, ExprCall, ExprClosure, ExprForLoop, ExprIf, ExprLit,
    ExprMatch, ExprMethodCall, ExprPath, ExprRange, ExprWhile, Ident, Item, ItemConst, Lit, Local,
    Macro, Pat, PatRange, RangeLimits, Stmt, Token,
};

/// Steps of evaluation before the check gives up (a long build-time loop).
const STEP_BUDGET_COUNT: usize = 1_000_000;

/// Integer methods that the `assert!`s of programs use.
const INTEGER_METHODS: [&str; 6] = [
    "is_multiple_of",
    "is_power_of_two",
    "min",
    "max",
    "trailing_zeros",
    "count_ones",
];

/// Evaluates expressions, and builds the program they describe.
pub struct Evaluator {
    builder: Builder,
    scopes: Scopes,
    /// Source of each statement name given to `Builder::at`. Arrival Usage.
    contexts: Vec<(&'static str, Span)>,
    step_count: usize,
    /// Parameters have values: an `assert!` the check cannot decide gives
    /// up, and a failing one rejects the values.
    sweep: bool,
    rejected: bool,
    has_stand_ins: bool,
    file: Rc<ProgramFile>,
}

impl Evaluator {
    /// An evaluator for a function of `file` where `names` are known. In a
    /// `sweep`, a failing `assert!` rejects these names.
    pub fn new(file: Rc<ProgramFile>, names: HashMap<String, Value>, sweep: bool) -> Self {
        let mut scopes = Scopes::from_names(file.consts().clone());
        scopes.enter(names);
        Evaluator {
            builder: Builder::new(0u8),
            scopes,
            contexts: Vec::new(),
            step_count: 0,
            sweep,
            rejected: false,
            has_stand_ins: false,
            file,
        }
    }

    /// An `assert!` refused the names.
    pub fn is_rejected(&self) -> bool {
        self.rejected
    }

    /// An operand (delay, side value) was unknown and given a stand-in: the
    /// layout holds, the timing does not.
    pub fn has_stand_ins(&self) -> bool {
        self.has_stand_ins
    }

    /// Where the statement that `Builder::at` was given as `name` is.
    pub fn span_of(&self, name: &'static str) -> Option<Span> {
        let mut contexts = self.contexts.iter();
        let found = contexts.find(|(context, _)| std::ptr::eq(*context, name));
        found.map(|(_, span)| *span)
    }

    /// The place and the rest of a message that reads "`statement`: rest".
    pub fn located<'m>(&self, message: &'m str) -> Option<(Span, &'m str)> {
        self.contexts.iter().find_map(|&(context, span)| {
            let rest = message.strip_prefix('`')?.strip_prefix(context)?;
            Some((span, rest.strip_prefix("`: ")?))
        })
    }

    /// Runs `body` on a builder with `side_set` side-set bits, 0 without.
    pub fn evaluate_program(&mut self, side_set: Option<&Expr>, body: &Block) -> Eval<Builder> {
        let side_count = match side_set {
            Some(expr) => self.evaluate(expr)?.to_int()?,
            None => 0,
        };
        self.builder = Builder::new(i64::try_from(side_count).map_err(|_| GiveUp)?);
        self.evaluate_block(body)?;
        Ok(std::mem::replace(&mut self.builder, Builder::new(0u8)))
    }

    /// The step counts of a contract (`[a, b, c]`), without those that no
    /// contract can hold.
    pub fn evaluate_steps(&mut self, list: Option<&Expr>) -> Eval<Vec<u32>> {
        let elems = match list {
            Some(Expr::Array(array)) => &array.elems,
            Some(_) => return Err(GiveUp),
            None => return Ok(Vec::new()),
        };
        let mut steps = Vec::new();
        for elem in elems {
            let step = self.evaluate(elem)?.to_int()?;
            steps.extend(u32::try_from(step).ok());
        }
        Ok(steps)
    }

    pub fn evaluate(&mut self, expr: &Expr) -> Eval<Value> {
        self.count_step()?;
        match expr {
            Expr::Lit(node) => Ok(literal(&node.lit)),
            Expr::Path(node) if node.qself.is_none() => Ok(self.path(node)),
            Expr::Paren(node) => self.evaluate(&node.expr),
            Expr::Group(node) => self.evaluate(&node.expr),
            Expr::Block(node) => self.evaluate_block(&node.block),
            Expr::Unary(node) => Ok(self.evaluate(&node.expr)?.unary(&node.op)),
            Expr::Binary(node) => self.binary(node),
            Expr::Cast(node) => Ok(self.evaluate(&node.expr)?.cast(&node.ty)),
            Expr::If(node) => self.if_(node),
            Expr::Match(node) => self.match_(node),
            Expr::ForLoop(node) => self.for_(node),
            Expr::While(node) => self.while_(node),
            Expr::MethodCall(node) => self.method_call(node, expr),
            Expr::Call(node) => self.call(node),
            _ if uses_builder(expr) => Err(GiveUp),
            Expr::Reference(node) => self.evaluate(&node.expr),
            Expr::Tuple(node) => self.list(node.elems.iter()),
            Expr::Array(node) => self.list(node.elems.iter()),
            Expr::Macro(node) if node.mac.path.is_ident("matches") => self.matches(&node.mac),
            Expr::Macro(node) => self.assertion(&node.mac).map(|()| Value::Unit),
            _ => Ok(Value::Unknown),
        }
    }
}

impl Evaluator {
    fn count_step(&mut self) -> Eval<()> {
        self.step_count += 1;
        if self.step_count > STEP_BUDGET_COUNT {
            return Err(GiveUp);
        }
        Ok(())
    }

    /// Runs `action` in a scope of its own.
    fn scoped<T>(&mut self, action: impl FnOnce(&mut Self) -> Eval<T>) -> Eval<T> {
        self.scopes.enter(HashMap::new());
        let result = action(self);
        self.scopes.leave();
        result
    }

    fn evaluate_block(&mut self, block: &Block) -> Eval<Value> {
        self.scoped(|evaluator| {
            let mut last = Value::Unit;
            for stmt in &block.stmts {
                evaluator.count_step()?;
                last = evaluator.stmt(stmt)?;
            }
            Ok(last)
        })
    }

    /// The value of the block if `stmt` is its last statement.
    fn stmt(&mut self, stmt: &Stmt) -> Eval<Value> {
        match stmt {
            Stmt::Local(local) => self.local(local)?,
            Stmt::Item(Item::Const(item)) => self.constant(item)?,
            Stmt::Item(_) => {}
            // `assert!` and the like: they cannot add instructions, but in a
            // sweep an `assert!` rejects parameter values.
            Stmt::Macro(node) => self.assertion(&node.mac)?,
            Stmt::Expr(expr, None) => return self.evaluate(expr),
            Stmt::Expr(expr, Some(_)) => drop(self.evaluate(expr)?),
        }
        Ok(Value::Unit)
    }

    fn constant(&mut self, item: &ItemConst) -> Eval<()> {
        let value = self.evaluate(&item.expr)?;
        self.scopes.bind(item.ident.to_string(), value);
        Ok(())
    }

    fn local(&mut self, local: &Local) -> Eval<()> {
        let value = match &local.init {
            Some(init) if init.diverge.is_none() => self.evaluate(&init.expr)?,
            Some(init) if uses_builder(&init.expr) => return Err(GiveUp),
            _ => Value::Unknown,
        };
        self.scopes.bind_pattern(&local.pat, value);
        Ok(())
    }

    fn path(&self, node: &ExprPath) -> Value {
        let segments = node.path.segments.iter();
        let segments: Vec<String> = segments.map(|s| s.ident.to_string()).collect();
        match segments.as_slice() {
            [name] => self.scopes.value_of(name),
            [first, .., isa, isa_enum, variant] if first == "ferisc" && isa == "isa" => {
                Value::Variant(isa_enum.clone(), variant.clone())
            }
            _ => Value::Unknown,
        }
    }

    fn list<'e>(&mut self, items: impl Iterator<Item = &'e Expr>) -> Eval<Value> {
        let items: Eval<Vec<Value>> = items.map(|item| self.evaluate(item)).collect();
        items.map(Value::List)
    }

    fn binary(&mut self, node: &ExprBinary) -> Eval<Value> {
        let left = self.evaluate(&node.left)?;
        match left.short_circuit(&node.op) {
            Some(value) => Ok(value),
            None => Ok(left.binary(&node.op, self.evaluate(&node.right)?)),
        }
    }

    fn if_(&mut self, node: &ExprIf) -> Eval<Value> {
        if matches!(&*node.cond, Expr::Let(_)) {
            return Err(GiveUp);
        }
        let holds = self.evaluate(&node.cond)?.to_bool()?;
        match (holds, &node.else_branch) {
            (true, _) => self.evaluate_block(&node.then_branch),
            (false, Some((_, otherwise))) => self.evaluate(otherwise),
            (false, None) => Ok(Value::Unit),
        }
    }

    fn while_(&mut self, node: &ExprWhile) -> Eval<Value> {
        while self.evaluate(&node.cond)?.to_bool()? {
            self.evaluate_block(&node.body)?;
            self.count_step()?;
        }
        Ok(Value::Unit)
    }

    /// A `for` over a range of known bounds.
    fn for_(&mut self, node: &ExprForLoop) -> Eval<Value> {
        let Expr::Range(range) = &*node.expr else {
            return Err(GiveUp);
        };
        let (Some(start), Some(last)) = self.range_bounds(range)? else {
            return Err(GiveUp);
        };
        for n in start..=last {
            self.count_step()?;
            self.scoped(|evaluator| {
                evaluator.scopes.bind_pattern(&node.pat, Value::Int(n));
                evaluator.evaluate_block(&node.body)
            })?;
        }
        Ok(Value::Unit)
    }

    /// The first and the last value of a range.
    fn range_bounds(&mut self, range: &ExprRange) -> Eval<(Option<i128>, Option<i128>)> {
        let first = self.bound(range.start.as_deref())?;
        let end = self.bound(range.end.as_deref())?;
        match range.limits {
            RangeLimits::Closed(_) => Ok((first, end)),
            RangeLimits::HalfOpen(_) => Ok((first, end.map(|end| end - 1))),
        }
    }

    fn bound(&mut self, expr: Option<&Expr>) -> Eval<Option<i128>> {
        match expr {
            Some(expr) => self.evaluate(expr)?.to_int().map(Some),
            None => Ok(None),
        }
    }

    fn match_(&mut self, node: &ExprMatch) -> Eval<Value> {
        let scrutinee = self.evaluate(&node.expr)?.to_int()?;
        for arm in &node.arms {
            if let Some(value) = self.scoped(|evaluator| evaluator.arm(arm, scrutinee))? {
                return Ok(value);
            }
        }
        Err(GiveUp)
    }

    /// The value of `arm` if it takes `n`.
    fn arm(&mut self, arm: &Arm, n: i128) -> Eval<Option<Value>> {
        match self.pattern_takes(&arm.pat, n)? {
            true => self.evaluate(&arm.body).map(Some),
            false => Ok(None),
        }
    }

    /// Does `pat` match `n`? Binds its name, if it has one.
    fn pattern_takes(&mut self, pat: &Pat, n: i128) -> Eval<bool> {
        match pat {
            Pat::Wild(_) => Ok(true),
            Pat::Ident(ident)
                if ident.subpat.is_none()
                    && ident.ident.to_string().starts_with(char::is_lowercase) =>
            {
                Ok(self.name_takes(&ident.ident, n))
            }
            Pat::Lit(lit) => Ok(self.evaluate(&Expr::Lit(lit.clone()))?.to_int()? == n),
            Pat::Range(range) => self.range_pattern_takes(range, n),
            Pat::Or(or) => self.any_pattern_takes(or.cases.iter(), n),
            Pat::Paren(paren) => self.pattern_takes(&paren.pat, n),
            Pat::Guard(guard) => {
                Ok(self.pattern_takes(&guard.pat, n)? && self.evaluate(&guard.guard)?.to_bool()?)
            }
            _ => Err(GiveUp),
        }
    }

    /// A name takes any value, and is bound to it.
    fn name_takes(&mut self, name: &Ident, n: i128) -> bool {
        self.scopes.bind(name.to_string(), Value::Int(n));
        true
    }

    fn any_pattern_takes<'p>(
        &mut self,
        cases: impl Iterator<Item = &'p Pat>,
        n: i128,
    ) -> Eval<bool> {
        for case in cases {
            if self.pattern_takes(case, n)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn range_pattern_takes(&mut self, range: &PatRange, n: i128) -> Eval<bool> {
        let low = self.bound(range.start.as_deref())?.unwrap_or(i128::MIN);
        let high = self.bound(range.end.as_deref())?.unwrap_or(i128::MAX);
        match range.limits {
            RangeLimits::Closed(_) => Ok((low..=high).contains(&n)),
            RangeLimits::HalfOpen(_) => Ok((low..high).contains(&n)),
        }
    }

    fn method_call(&mut self, call: &ExprMethodCall, whole: &Expr) -> Eval<Value> {
        let name = call.method.to_string();
        let args: Vec<&Expr> = call.args.iter().collect();
        match (name.as_str(), args.as_slice(), &*call.receiver) {
            ("contains", [value], Expr::Array(array)) => self.array_contains(array, value),
            ("contains", [value], receiver) if range_of(receiver).is_some() => {
                self.range_contains(receiver, value)
            }
            ("all", [test], receiver) if iterated_array(receiver).is_some() => {
                self.quantified(receiver, test, true)
            }
            ("any", [test], receiver) if iterated_array(receiver).is_some() => {
                self.quantified(receiver, test, false)
            }
            (name, [] | [_], receiver)
                if INTEGER_METHODS.contains(&name) && !uses_builder(receiver) =>
            {
                self.integer_method(name, receiver, args.first().copied())
            }
            _ => self.method_chain(whole),
        }
    }

    /// `(a..=b).contains(&n)`, as `assert!`s write parameter ranges.
    fn range_contains(&mut self, range: &Expr, value: &Expr) -> Eval<Value> {
        let range = range_of(range).ok_or(GiveUp)?;
        let (first, last) = self.range_bounds(range)?;
        match self.evaluate(value)? {
            Value::Int(n) => Ok(Value::Bool(
                first.is_none_or(|first| n >= first) && last.is_none_or(|last| n <= last),
            )),
            _ => Ok(Value::Unknown),
        }
    }

    /// `[1, 2, 4].contains(&n)`.
    fn array_contains(&mut self, array: &ExprArray, value: &Expr) -> Eval<Value> {
        if uses_builder(array) {
            return Err(GiveUp);
        }
        let items = self.list(array.elems.iter())?.into_list()?;
        let value = self.evaluate(value)?;
        let mut all = items.iter().chain([&value]);
        match all.all(|item| matches!(item, Value::Int(_))) {
            true => Ok(Value::Bool(items.contains(&value))),
            false => Ok(Value::Unknown),
        }
    }

    /// `[a, b].iter().all(|t| ..)`, or `.any(..)` when not `all`.
    fn quantified(&mut self, iterated: &Expr, test: &Expr, all: bool) -> Eval<Value> {
        let array = iterated_array(iterated).ok_or(GiveUp)?;
        if uses_builder(array) {
            return Err(GiveUp);
        }
        let items = self.list(array.elems.iter())?.into_list()?;
        let test = match test {
            Expr::Closure(closure) if closure.inputs.len() == 1 => closure,
            _ => return Err(GiveUp),
        };
        let mut answer = Value::Bool(all);
        for item in items {
            match self.test_item(test, item)? {
                Value::Bool(b) if b != all => return Ok(Value::Bool(b)),
                Value::Bool(_) => {}
                _ => answer = Value::Unknown,
            }
        }
        Ok(answer)
    }

    fn test_item(&mut self, test: &ExprClosure, item: Value) -> Eval<Value> {
        self.scoped(|evaluator| {
            evaluator.scopes.bind_pattern(&test.inputs[0], item);
            evaluator.evaluate(&test.body)
        })
    }

    fn integer_method(&mut self, name: &str, receiver: &Expr, arg: Option<&Expr>) -> Eval<Value> {
        let receiver = self.evaluate(receiver)?;
        let arg = arg.map(|arg| self.evaluate(arg)).transpose()?;
        Ok(receiver.integer_method(name, arg))
    }

    /// Calls on the builder; another method is unknown.
    fn method_chain(&mut self, whole: &Expr) -> Eval<Value> {
        let mut chain = Vec::new();
        let mut base = whole;
        while let Expr::MethodCall(call) = base {
            chain.push(call);
            base = &call.receiver;
        }
        let on_builder = matches!(base, Expr::Path(path)
            if path.path.is_ident(&BodyCompiler::builder_ident()));
        match (on_builder, chain.pop()) {
            (true, Some(call)) => self.builder_call(call, &chain),
            _ if uses_builder(whole) => Err(GiveUp),
            _ => Ok(Value::Unknown),
        }
    }

    /// `call` on the builder, then `modifiers`, the last one first.
    fn builder_call(
        &mut self,
        call: &ExprMethodCall,
        modifiers: &[&ExprMethodCall],
    ) -> Eval<Value> {
        // The values of the modifiers cannot build instructions, so
        // evaluating them before the instruction is emitted changes nothing
        // (and `Emitted` holds the builder).
        let (method, args) = self.known_call(call)?;
        let modifiers: Eval<Vec<_>> = modifiers
            .iter()
            .rev()
            .map(|modifier| self.known_call(modifier))
            .collect();
        let call_on_builder = BuilderCall {
            method,
            args,
            modifiers: modifiers?,
        };
        self.has_stand_ins |= call_on_builder.has_unknown_timing();
        match call_on_builder.method.as_str() {
            "at" => self.enter_statement(call),
            _ => call_on_builder.apply(&mut self.builder),
        }
    }

    fn known_call(&mut self, call: &ExprMethodCall) -> Eval<(String, Vec<Value>)> {
        let args: Eval<Vec<Value>> = call.args.iter().map(|arg| self.evaluate(arg)).collect();
        Ok((call.method.to_string(), args?))
    }

    /// `builder.at("statement")`, where the text has the place of the
    /// statement.
    fn enter_statement(&mut self, call: &ExprMethodCall) -> Eval<Value> {
        let Some(Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        })) = call.args.first()
        else {
            return Err(GiveUp);
        };
        let context: &'static str = Box::leak(text.value().into_boxed_str());
        self.contexts.push((context, text.span()));
        self.builder.at(context);
        Ok(Value::Unit)
    }

    fn call(&mut self, call: &ExprCall) -> Eval<Value> {
        let Expr::Path(function) = &*call.func else {
            return unknown_unless_built(call);
        };
        let segments = function.path.segments.iter();
        let segments: Vec<String> = segments.map(|s| s.ident.to_string()).collect();
        let args: Vec<&Expr> = call.args.iter().collect();
        match (segments.as_slice(), args.as_slice()) {
            ([ty, from], [value]) if from == "from" && Value::wrapped(0, ty).is_some() => {
                self.integer_from(ty, value)
            }
            ([.., owner, emit], [fragment, _]) if owner == "Fragment" && emit == "emit" => {
                self.fragment(fragment)
            }
            _ => unknown_unless_built(call),
        }
    }

    /// `u32::from(n)` and the like.
    fn integer_from(&mut self, ty: &str, value: &Expr) -> Eval<Value> {
        match self.evaluate(value)? {
            Value::Int(n) => Ok(Value::from_checked(Value::wrapped(n, ty))),
            Value::Bool(b) => Ok(Value::Int(i128::from(b))),
            _ => Ok(Value::Unknown),
        }
    }

    /// `::ferisc::Fragment::emit(fragment(args), builder)` with a fragment of
    /// the same file: its instructions, inline.
    fn fragment(&mut self, fragment: &Expr) -> Eval<Value> {
        let Expr::Call(call) = fragment else {
            return Err(GiveUp);
        };
        let Expr::Path(function) = &*call.func else {
            return Err(GiveUp);
        };
        let name = function.path.get_ident().ok_or(GiveUp)?.to_string();
        let file = self.file.clone();
        let (names, body) = file.fragment(&name)?;
        if names.len() != call.args.len() {
            return Err(GiveUp);
        }
        let mut params = HashMap::new();
        for (name, arg) in names.iter().zip(&call.args) {
            params.insert(name.clone(), self.evaluate(arg)?);
        }
        // The fragment sees its parameters and the file, not the caller.
        let mut scopes = Scopes::from_names(file.consts().clone());
        scopes.enter(params);
        let caller = std::mem::replace(&mut self.scopes, scopes);
        let result = self.evaluate_block(&body);
        self.scopes = caller;
        result.map(|_| Value::Unit)
    }

    /// `matches!(n, 1 | 2 | 4)` on an integer.
    fn matches(&mut self, mac: &Macro) -> Eval<Value> {
        let parser = |input: ParseStream| -> syn::Result<(Expr, Pat)> {
            let expr: Expr = input.parse()?;
            input.parse::<Token![,]>()?;
            Ok((expr, Pat::parse_multi_with_leading_vert(input)?))
        };
        let (expr, pat) = parse_macro(mac, parser)?;
        match self.evaluate(&expr)? {
            Value::Int(n) => self
                .scoped(|evaluator| evaluator.pattern_takes(&pat, n))
                .map(Value::Bool),
            _ => Ok(Value::Unknown),
        }
    }

    /// `assert!(condition, ..)` in a sweep: a false condition rejects the
    /// parameter values; one the check cannot decide gives up.
    fn assertion(&mut self, mac: &Macro) -> Eval<()> {
        if !self.sweep || !mac.path.is_ident("assert") {
            return Ok(());
        }
        let args = parse_macro(mac, Punctuated::<Expr, Token![,]>::parse_terminated)?;
        let holds = self.evaluate(args.first().ok_or(GiveUp)?)?.to_bool()?;
        self.rejected |= !holds;
        holds.then_some(()).ok_or(GiveUp)
    }
}

fn parse_macro<P: Parser>(mac: &Macro, parser: P) -> Eval<P::Output> {
    mac.parse_body_with(parser).map_err(|_| GiveUp)
}

fn literal(lit: &Lit) -> Value {
    match lit {
        Lit::Int(int) => Value::from_checked(int.base10_parse().ok()),
        Lit::Bool(b) => Value::Bool(b.value),
        Lit::Str(text) => Value::Str(text.value()),
        _ => Value::Unknown,
    }
}

/// The generated code of `node` calls the builder, so skipping it would lose
/// instructions.
fn uses_builder(node: impl ToTokens) -> bool {
    let builder = BodyCompiler::builder_ident().to_string();
    SourceTokens::from_node(node).mentions_name(&builder)
}

fn unknown_unless_built(node: impl ToTokens) -> Eval<Value> {
    match uses_builder(node) {
        true => Err(GiveUp),
        false => Ok(Value::Unknown),
    }
}

/// The range in `(a..=b)` or `a..b`, through parentheses.
fn range_of(expr: &Expr) -> Option<&ExprRange> {
    match expr {
        Expr::Range(range) => Some(range),
        Expr::Paren(paren) => range_of(&paren.expr),
        Expr::Group(group) => range_of(&group.expr),
        _ => None,
    }
}

/// The array in `[a, b].iter()`.
fn iterated_array(expr: &Expr) -> Option<&ExprArray> {
    let Expr::MethodCall(call) = expr else {
        return None;
    };
    match &*call.receiver {
        Expr::Array(array) if call.method == "iter" && call.args.is_empty() => Some(array),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn evaluate(expr: Expr) -> Eval<Value> {
        let names = HashMap::from([("n".to_string(), Value::Int(6))]);
        Evaluator::new(Rc::default(), names, true).evaluate(&expr)
    }

    #[test]
    fn arithmetic_is_rusts() {
        assert_eq!(evaluate(parse_quote!((n * 50) as u8)), Ok(Value::Int(44)));
        assert_eq!(evaluate(parse_quote!(n / 0)), Ok(Value::Unknown));
        assert_eq!(evaluate(parse_quote!(-n & 3)), Ok(Value::Int(2)));
    }

    #[test]
    fn a_logical_operator_stops_early() {
        let value = evaluate(parse_quote!(n == 0 && unknown));
        assert_eq!(value, Ok(Value::Bool(false)));
        let value = evaluate(parse_quote!(unknown || n == 6));
        assert_eq!(value, Ok(Value::Unknown));
    }

    #[test]
    fn a_match_takes_its_first_arm() {
        let value = evaluate(parse_quote!(match n {
            0..6 => 1,
            m if m > 6 => 2,
            6 | 7 => 3,
            _ => 4,
        }));
        assert_eq!(value, Ok(Value::Int(3)));
    }

    #[test]
    fn parameter_checks_are_understood() {
        let holds = |expr: Expr| assert_eq!(evaluate(expr), Ok(Value::Bool(true)));
        holds(parse_quote!((1..=6).contains(&n)));
        holds(parse_quote!(!(1..6).contains(&n)));
        holds(parse_quote!([2, 4, 6].contains(&n)));
        holds(parse_quote!([n, 3].iter().all(|t| (3..7).contains(t))));
        holds(parse_quote!(matches!(n, 1 | 5..=7)));
        holds(parse_quote!(n.is_multiple_of(3) && n.min(4) == 4));
    }

    #[test]
    fn a_loop_without_end_gives_up() {
        assert_eq!(evaluate(parse_quote!(while true {})), Err(GiveUp));
    }

    #[test]
    fn an_unknown_decision_gives_up() {
        assert_eq!(
            evaluate(parse_quote!(if unknown { 1 } else { 2 })),
            Err(GiveUp)
        );
    }

    #[test]
    fn a_failed_assertion_rejects_the_parameters() {
        let names = HashMap::from([("n".to_string(), Value::Int(6))]);
        let mut evaluator = Evaluator::new(Rc::default(), names, true);
        let body: Block = parse_quote!({
            assert!(n < 6, "too long");
        });
        assert_eq!(
            evaluator.evaluate_program(None, &body).map(drop),
            Err(GiveUp)
        );
        assert!(evaluator.is_rejected());
    }
}
