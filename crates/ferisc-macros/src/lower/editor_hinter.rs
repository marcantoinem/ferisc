//! Code that only an editor looks at.

use super::builtin_qualifier::BuiltinQualifier;
use super::while_test::WhileTest;
use crate::vocabulary::{ExprView, Word};
use proc_macro2::{TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{Expr, Stmt};

/// Hints the builtins of a program to an editor, so that it documents and
/// completes them.
pub struct EditorHinter;

impl EditorHinter {
    /// The builtin call of a statement or of a condition as Rust reads it, on
    /// the items of `ferisc::builtins`, for rust-analyzer alone: this is
    /// where it finds the parameters to show while the arguments are typed.
    /// rustc never sees it, so it costs a build nothing and cannot fail one.
    pub fn hint_call(statement: &Expr) -> TokenStream {
        let Some(mut call) = builtin_call(statement).cloned() else {
            return TokenStream::new();
        };
        BuiltinQualifier.qualify(&mut call);
        quote!(#[cfg(rust_analyzer)] let _ = || #call;)
    }

    /// `let _ = ::ferisc::builtins::name;` for every builtin that `stmts`
    /// name, with the span of the name: an editor then shows the builtin's
    /// documentation on hover and can go to its definition.
    pub fn hint_names(stmts: &[Stmt]) -> TokenStream {
        stmts
            .iter()
            .map(|stmt| name_hints(stmt.to_token_stream()))
            .collect()
    }
}

/// The builtin call of a statement: the statement itself, or its condition.
fn builtin_call(statement: &Expr) -> Option<&Expr> {
    let call = match statement {
        Expr::If(node) => &node.cond,
        Expr::While(node) => WhileTest::from_node(node).ok()?.test,
        other => other,
    };
    let view = ExprView::new(call);
    (view.is_builtin_chain() && view.has_known_methods()).then_some(call)
}

fn name_hints(tokens: TokenStream) -> TokenStream {
    tokens
        .into_iter()
        .map(|tree| match tree {
            TokenTree::Ident(ident) => name_hint(Word { ident: &ident }),
            TokenTree::Group(group) => name_hints(group.stream()),
            _ => TokenStream::new(),
        })
        .collect()
}

fn name_hint(word: Word) -> TokenStream {
    let ident = word.ident;
    if word.is_valued_step_method() {
        return quote!(let _: fn(_, u32) -> _ = ::ferisc::builtins::Step::#ident;);
    }
    if word.is_step_method() {
        return quote!(let _ = ::ferisc::builtins::Step::#ident;);
    }
    if word.is_builtin() || word.is_register() {
        return quote!(#[allow(unused_imports)] use ::ferisc::builtins::#ident as _;);
    }
    TokenStream::new()
}
