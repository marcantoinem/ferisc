use crate::vocabulary::Word;
use syn::visit_mut::{self, VisitMut};
use syn::{BinOp, Expr, ExprCall, Ident};

/// Spells the builtins of an expression `::ferisc::builtins::name`, each
/// name keeping its place in the source.
pub struct BuiltinQualifier;

impl BuiltinQualifier {
    pub fn qualify(&mut self, expr: &mut Expr) {
        self.visit_expr_mut(expr);
    }

    fn path(ident: &Ident) -> Expr {
        syn::parse_quote!(::ferisc::builtins::#ident)
    }

    fn qualify_function(&mut self, call: &mut ExprCall) {
        let builtin = Word::from_call(call).filter(|word| word.is_builtin());
        match builtin.map(|word| Self::path(word.ident)) {
            Some(path) => *call.func = path,
            None => self.visit_expr_mut(&mut call.func),
        }
    }
}

impl VisitMut for BuiltinQualifier {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        let Expr::Path(path) = expr else {
            return visit_mut::visit_expr_mut(self, expr);
        };
        let ident = path.path.get_ident().filter(|_| path.qself.is_none());
        if let Some(ident) = ident.filter(|ident| Word { ident }.is_register()) {
            *expr = Self::path(ident);
        }
    }

    fn visit_expr_call_mut(&mut self, call: &mut ExprCall) {
        if let Some(on) = awaited_level(call) {
            call.args[0] = on;
        }
        self.qualify_function(call);
        for arg in &mut call.args {
            self.visit_expr_mut(arg);
        }
    }
}

/// The argument of `wait(pin(0) == 0)` as a call of a method of `WaitOn`, as
/// Rust's `==` gives a `bool`.
fn awaited_level(call: &ExprCall) -> Option<Expr> {
    if !Word::from_call(call).is_some_and(|word| word.ident == "wait") {
        return None;
    }
    let Expr::Binary(binary) = call.args.first()? else {
        return None;
    };
    let (on, level) = (&binary.left, &binary.right);
    matches!(binary.op, BinOp::Eq(_)).then(|| syn::parse_quote!(#on.__level(#level)))
}
