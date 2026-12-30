//! `break`, `continue` and `return`.

use syn::{Block, Error, Expr, Lifetime, Stmt};

/// A statement that is one jump.
#[derive(Clone, Copy)]
pub enum Jump<'a> {
    Break(Option<&'a Lifetime>),
    Continue(Option<&'a Lifetime>),
    Return,
}

impl<'a> Jump<'a> {
    /// `None` for another expression.
    pub fn from_expr(expr: &'a Expr) -> syn::Result<Option<Self>> {
        match expr {
            Expr::Break(node) => match &node.expr {
                Some(value) => Err(Error::new_spanned(
                    value,
                    "`break` cannot carry a value here",
                )),
                None => Ok(Some(Jump::Break(node.label.as_ref()))),
            },
            Expr::Continue(node) => Ok(Some(Jump::Continue(node.label.as_ref()))),
            Expr::Return(node) => match &node.expr {
                Some(value) => Err(Error::new_spanned(
                    value,
                    "a ferisc function returns nothing",
                )),
                None => Ok(Some(Jump::Return)),
            },
            _ => Ok(None),
        }
    }

    /// The jump that is all there is in `block`, and its expression.
    pub fn from_block(block: &'a Block) -> Option<(Self, &'a Expr)> {
        let [Stmt::Expr(expr, _)] = block.stmts.as_slice() else {
            return None;
        };
        let attrs = match expr {
            Expr::Break(node) => &node.attrs,
            Expr::Continue(node) => &node.attrs,
            Expr::Return(node) => &node.attrs,
            _ => return None,
        };
        if !attrs.is_empty() {
            return None;
        }
        // A value is refused where the block is compiled.
        let jump = Self::from_expr(expr).ok().flatten()?;
        Some((jump, expr))
    }
}
