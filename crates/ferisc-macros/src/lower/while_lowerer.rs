//! `while`.

use super::body_compiler::BodyCompiler;
use super::condition::Condition;
use super::frame::{Frame, FrameKind};
use super::modifiers::Modifiers;
use super::while_test::WhileTest;
use proc_macro2::TokenStream;
use quote::quote;
use syn::spanned::Spanned;
use syn::{Error, ExprWhile, Ident, Stmt};

/// Lowers a `while` on a hardware condition to jumps, and leaves the others
/// to Rust.
pub struct WhileLowerer<'c> {
    compiler: &'c mut BodyCompiler,
}

impl<'c> WhileLowerer<'c> {
    pub fn new(compiler: &'c mut BodyCompiler) -> Self {
        WhileLowerer { compiler }
    }

    pub fn lower(mut self, node: &ExprWhile, modifiers: Modifiers) -> syn::Result<TokenStream> {
        let test = WhileTest::from_node(node)?;
        let Some(mut condition) = Condition::from_expr(test.test)? else {
            return self.lower_unrolled(node, &test, &modifiers);
        };
        condition.modifiers.add(modifiers)?;
        Ok(self.lower_jumps(node, &test, &condition))
    }
}

impl WhileLowerer<'_> {
    fn lower_unrolled(
        &mut self,
        node: &ExprWhile,
        test: &WhileTest,
        modifiers: &Modifiers,
    ) -> syn::Result<TokenStream> {
        if test.body_first.is_some() {
            return Err(Error::new_spanned(
                test.test,
                format!(
                    "a hardware condition is needed here; {}",
                    Condition::EXPECTED
                ),
            ));
        }
        if !modifiers.is_empty() {
            return Err(Error::new_spanned(
                &node.cond,
                "`side` and `delay` apply to a jump, and this loop is unrolled at build time",
            ));
        }
        let frame = Frame::from_label(node.label.as_ref(), FrameKind::Unrolled);
        let body = self.compiler.compile_frame(frame, &node.body.stmts);
        let (label, test) = (&node.label, &node.cond);
        Ok(quote!(#label while #test #body))
    }

    fn lower_jumps(
        &mut self,
        node: &ExprWhile,
        test: &WhileTest,
        condition: &Condition,
    ) -> TokenStream {
        let labels = [(); 3].map(|()| self.compiler.next_label());
        let [top, check, end] = &labels;
        // The test of a negated `while` sits at the top.
        let next = match condition.negated && test.body_first.is_none() {
            true => top,
            false => check,
        };
        let stmts: &[Stmt] = test.body_first.unwrap_or(&node.body.stmts);
        let kind = FrameKind::Loop {
            end: end.clone(),
            next: next.clone(),
        };
        let frame = Frame::from_label(node.label.as_ref(), kind);
        let body = self.compiler.compile_frame(frame, stmts);
        let jumps = self.jumps(node, test, condition, &labels, &body);
        let builder = self.compiler.builder();
        quote! {
            let #top = #builder.label();
            let #check = #builder.label();
            let #end = #builder.label();
            #jumps
            #builder.bind(#end);
        }
    }

    fn jumps(
        &self,
        node: &ExprWhile,
        test: &WhileTest,
        condition: &Condition,
        [top, check, end]: &[Ident; 3],
        body: &TokenStream,
    ) -> TokenStream {
        let builder = self.compiler.builder();
        let expr = test.test;
        let at = self.compiler.at_span(quote!(while #expr), expr.span());
        let name = self.compiler.loop_name(node.label.as_ref(), top);
        let chain = condition.modifiers.to_chain();
        let side = condition.modifiers.to_side_chain();
        let cond = &condition.cond;
        let always = quote!(::ferisc::isa::Cond::Always);
        let start = quote! { #builder.bind(#top); #name };
        let again = quote! { #at #builder.jmp(#cond, #top) #chain; };
        let leave = quote! { #at #builder.jmp(#cond, #end) #chain; };
        match (test.body_first.is_some(), condition.negated) {
            (true, false) => quote! {
                #start
                #body
                #builder.bind(#check);
                #again
            },
            (true, true) => quote! {
                #start
                #body
                #builder.bind(#check);
                #leave
                #builder.jmp(#always, #top) #side .synthetic();
            },
            (false, false) => quote! {
                #at #builder.jmp(#always, #check) #side .synthetic();
                #start
                #body
                #builder.bind(#check);
                #again
            },
            (false, true) => quote! {
                #builder.bind(#check);
                #start
                #leave
                #body
                #at #builder.jmp(#always, #top) #side .synthetic();
            },
        }
    }
}
