//! `for`.

use super::body_compiler::BodyCompiler;
use super::frame::{Frame, FrameKind};
use super::modifiers::Modifiers;
use crate::vocabulary::{ExprView, Register, SourceTokens};
use proc_macro2::TokenStream;
use quote::quote;
use syn::spanned::Spanned;
use syn::{Error, Expr, ExprForLoop, Pat, RangeLimits};

/// Lowers the hardware's counted loop, `for _ in 0..=x`: the body, then
/// `jmp x--`. Leaves the others to Rust.
pub struct ForLowerer<'c> {
    compiler: &'c mut BodyCompiler,
}

impl<'c> ForLowerer<'c> {
    pub fn new(compiler: &'c mut BodyCompiler) -> Self {
        ForLowerer { compiler }
    }

    pub fn lower(mut self, node: &ExprForLoop, modifiers: &Modifiers) -> syn::Result<TokenStream> {
        match countdown(&node.expr) {
            Some(cond) => self.lower_counted(node, &cond, modifiers),
            None => self.lower_unrolled(node, modifiers),
        }
    }
}

impl ForLowerer<'_> {
    fn lower_unrolled(
        &mut self,
        node: &ExprForLoop,
        modifiers: &Modifiers,
    ) -> syn::Result<TokenStream> {
        if SourceTokens::from_node(&node.expr).mentions_register() {
            return Err(Error::new_spanned(
                &node.expr,
                "the hardware loop is `for _ in 0..=x` (or `y`): it runs x + 1 times and leaves x at \
                 0xFFFF_FFFF; any other range must be a build-time value",
            ));
        }
        if !modifiers.is_empty() {
            return Err(Error::new_spanned(
                &node.expr,
                "`side` and `delay` apply to a jump, and this loop is unrolled at build time",
            ));
        }
        let frame = Frame::from_label(node.label.as_ref(), FrameKind::Unrolled);
        let body = self.compiler.compile_frame(frame, &node.body.stmts);
        let (label, pat, range) = (&node.label, &node.pat, &node.expr);
        Ok(quote!(#label for #pat in #range #body))
    }

    fn lower_counted(
        &mut self,
        node: &ExprForLoop,
        cond: &TokenStream,
        modifiers: &Modifiers,
    ) -> syn::Result<TokenStream> {
        if !matches!(&*node.pat, Pat::Wild(_)) {
            return Err(Error::new_spanned(
                &node.pat,
                "the counter lives on the chip and has no build-time value: write `for _ in ...`",
            ));
        }
        let [top, check, end] = [(); 3].map(|()| self.compiler.next_label());
        let kind = FrameKind::Loop {
            end: end.clone(),
            next: check.clone(),
        };
        let frame = Frame::from_label(node.label.as_ref(), kind);
        let body = self.compiler.compile_frame(frame, &node.body.stmts);
        let range = &node.expr;
        let at = self.compiler.at_span(quote!(for _ in #range), range.span());
        let name = self.compiler.loop_name(node.label.as_ref(), &top);
        let (builder, chain) = (self.compiler.builder(), modifiers.to_chain());
        Ok(quote! {
            let #check = #builder.label();
            let #end = #builder.label();
            let #top = #builder.here();
            #name
            #body
            #builder.bind(#check);
            #at #builder.jmp(#cond, #top) #chain;
            #builder.bind(#end);
        })
    }
}

/// The condition that counts down `x` in the range `0..=x`, or `y`.
fn countdown(range: &Expr) -> Option<TokenStream> {
    let Expr::Range(range) = range else {
        return None;
    };
    let (start, end) = (range.start.as_deref()?, range.end.as_deref()?);
    let closed = matches!(range.limits, RangeLimits::Closed(_));
    if !closed || !ExprView::new(start).is_zero() {
        return None;
    }
    match ExprView::new(end).register() {
        Some(Register::X) => Some(quote!(::ferisc::isa::Cond::XDec)),
        Some(Register::Y) => Some(quote!(::ferisc::isa::Cond::YDec)),
        _ => None,
    }
}
