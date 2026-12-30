//! The two forms of `while`.

use syn::{Error, Expr, ExprBlock, ExprWhile, Stmt};

/// What a `while` tests, and when.
pub struct WhileTest<'a> {
    pub test: &'a Expr,
    /// The body of `while { body; condition } {}`, which tests after it.
    pub body_first: Option<&'a [Stmt]>,
}

impl<'a> WhileTest<'a> {
    pub fn from_node(node: &'a ExprWhile) -> syn::Result<Self> {
        let Expr::Block(ExprBlock {
            label: None, block, ..
        }) = &*node.cond
        else {
            return Ok(Self::before_body(node));
        };
        if !node.body.stmts.is_empty() {
            return Ok(Self::before_body(node));
        }
        match block.stmts.split_last() {
            Some((Stmt::Expr(test, None), stmts)) => Ok(WhileTest {
                test,
                body_first: Some(stmts),
            }),
            _ => Err(Error::new_spanned(
                &node.cond,
                "the block must end with the condition, without `;`",
            )),
        }
    }

    fn before_body(node: &'a ExprWhile) -> Self {
        WhileTest {
            test: &node.cond,
            body_first: None,
        }
    }
}
