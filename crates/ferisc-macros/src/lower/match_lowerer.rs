//! `match`.

use super::body_compiler::BodyCompiler;
use crate::vocabulary::SourceTokens;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Expr, ExprBlock, ExprMatch, Stmt};

/// Lowers the arms of a `match`, which Rust chooses from.
pub struct MatchLowerer<'c> {
    compiler: &'c mut BodyCompiler,
}

impl<'c> MatchLowerer<'c> {
    pub fn new(compiler: &'c mut BodyCompiler) -> Self {
        MatchLowerer { compiler }
    }

    pub fn lower(mut self, node: &ExprMatch) -> syn::Result<TokenStream> {
        let scrutinee = &node.expr;
        if SourceTokens::from_node(scrutinee).mentions_register() {
            return Err(Error::new_spanned(
                scrutinee,
                "`match` picks an arm at build time and cannot look at a register",
            ));
        }
        let mut arms = TokenStream::new();
        for arm in &node.arms {
            // The pattern includes its `if` guard.
            let (pat, body) = (&arm.pat, self.lower_arm(&arm.body));
            arms.extend(quote!(#pat => #body,));
        }
        Ok(quote!(match #scrutinee { #arms }))
    }
}

impl MatchLowerer<'_> {
    fn lower_arm(&mut self, body: &Expr) -> TokenStream {
        match body {
            Expr::Block(ExprBlock {
                label: None, block, ..
            }) => self.compiler.compile_block(block),
            other => self
                .compiler
                .compile_scope(&[Stmt::Expr(other.clone(), None)]),
        }
    }
}
