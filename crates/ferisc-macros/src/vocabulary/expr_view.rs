//! What an expression means to the language.

use super::{Register, Word};
use syn::{Expr, Lit, UnOp};

/// An expression read as the language reads it.
#[derive(Clone, Copy)]
pub struct ExprView<'a>(&'a Expr);

impl<'a> ExprView<'a> {
    pub fn new(expr: &'a Expr) -> Self {
        ExprView(expr)
    }

    /// The register it names, if it is a bare register.
    pub fn register(self) -> Option<Register> {
        match self.0 {
            Expr::Path(path) if path.qself.is_none() => {
                path.path.get_ident().and_then(Register::from_ident)
            }
            Expr::Paren(paren) => ExprView(&paren.expr).register(),
            _ => None,
        }
    }

    /// The expression inside its parentheses.
    pub fn unparenthesized(self) -> &'a Expr {
        match self.0 {
            Expr::Paren(paren) => ExprView(&paren.expr).unparenthesized(),
            other => other,
        }
    }

    /// The literal 0.
    pub fn is_zero(self) -> bool {
        match self.unparenthesized() {
            Expr::Lit(lit) => matches!(&lit.lit, Lit::Int(int) if int.base10_digits() == "0"),
            _ => false,
        }
    }

    /// A builtin call followed by methods, `pull().if_empty()`, possibly
    /// negated.
    pub fn is_builtin_chain(self) -> bool {
        match self.0 {
            Expr::MethodCall(call) => ExprView(&call.receiver).is_builtin_chain(),
            Expr::Paren(paren) => ExprView(&paren.expr).is_builtin_chain(),
            Expr::Unary(unary) if matches!(unary.op, UnOp::Not(_)) => {
                ExprView(&unary.expr).is_builtin_chain()
            }
            Expr::Call(call) => Word::from_call(call).is_some_and(Word::is_builtin),
            _ => false,
        }
    }

    /// All the methods of a builtin chain are methods of the language.
    pub fn has_known_methods(self) -> bool {
        match self.0 {
            Expr::MethodCall(call) => {
                let method = Word {
                    ident: &call.method,
                };
                method.is_step_method() && ExprView(&call.receiver).has_known_methods()
            }
            Expr::Paren(paren) => ExprView(&paren.expr).has_known_methods(),
            Expr::Unary(unary) => ExprView(&unary.expr).has_known_methods(),
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn registers_are_bare_names() {
        let register = |expr: Expr| ExprView::new(&expr).register();
        assert_eq!(register(parse_quote!((x))), Some(Register::X));
        assert_eq!(register(parse_quote!(z)), None);
        assert_eq!(register(parse_quote!(x + 1)), None);
    }

    #[test]
    fn zero_is_a_literal() {
        let is_zero = |expr: Expr| ExprView::new(&expr).is_zero();
        assert!(is_zero(parse_quote!((0))));
        assert!(!is_zero(parse_quote!(1 - 1)));
        assert!(!is_zero(parse_quote!(3)));
    }

    #[test]
    fn a_chain_starts_with_a_builtin() {
        let is_chain = |expr: Expr| ExprView::new(&expr).is_builtin_chain();
        assert!(is_chain(parse_quote!(!(pull().noblock()))));
        assert!(!is_chain(parse_quote!(-dec(x))));
        assert!(!is_chain(parse_quote!(fragment().side(1))));
    }

    #[test]
    fn an_unknown_method_is_noticed_anywhere() {
        let is_known = |expr: Expr| ExprView::new(&expr).has_known_methods();
        assert!(is_known(parse_quote!(!(pull().noblock()).side(1))));
        assert!(!is_known(parse_quote!(pull().noblo().side(1))));
    }
}
