//! The attributes of a statement.

use syn::{Attribute, Expr};

/// Attributes that a statement carries, `#[side(1)]`.
pub struct StatementAttributes {
    pub attrs: Vec<Attribute>,
}

impl StatementAttributes {
    /// The attributes of `expr`, and `expr` without them. They sit on the
    /// expression itself or, for `a = b` and `a.b()`, on its leftmost
    /// operand.
    pub fn from_expr(mut expr: Expr) -> (Self, Expr) {
        let mut attrs = Vec::new();
        take_attributes(&mut expr, &mut attrs);
        (StatementAttributes { attrs }, expr)
    }
}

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
