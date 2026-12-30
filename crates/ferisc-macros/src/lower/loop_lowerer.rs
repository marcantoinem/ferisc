//! `loop`.

use super::body_compiler::BodyCompiler;
use super::break_finder::BreakFinder;
use super::frame::{Frame, FrameKind};
use super::modifiers::Modifiers;
use proc_macro2::TokenStream;
use quote::quote;
use syn::ExprLoop;

/// Lowers an endless loop to a jump back, or to the hardware wrap.
pub struct LoopLowerer<'c> {
    compiler: &'c mut BodyCompiler,
}

impl<'c> LoopLowerer<'c> {
    pub fn new(compiler: &'c mut BodyCompiler) -> Self {
        LoopLowerer { compiler }
    }

    /// Lowers `node`. When it is the `last` statement of a program and is
    /// never left, it costs nothing: the hardware wraps from its last
    /// instruction to its first.
    pub fn lower(self, node: &ExprLoop, modifiers: &Modifiers, last: bool) -> TokenStream {
        let wraps = last && modifiers.is_empty() && !BreakFinder::find(node);
        let (top, end) = (self.compiler.next_label(), self.compiler.next_label());
        let kind = FrameKind::Loop {
            end: end.clone(),
            next: top.clone(),
        };
        let frame = Frame::from_label(node.label.as_ref(), kind);
        let body = self.compiler.compile_frame(frame, &node.body.stmts);
        let name = self.compiler.loop_name(node.label.as_ref(), &top);
        let builder = self.compiler.builder();
        let at = self.compiler.at_span(quote!(loop), node.loop_token.span);
        let chain = modifiers.to_chain();
        match wraps {
            true => quote! {
                let #end = #builder.label();
                #builder.wrap_target();
                let #top = #builder.here();
                #name
                #body
                #builder.wrap();
                #builder.bind(#end);
            },
            false => quote! {
                let #end = #builder.label();
                let #top = #builder.here();
                #name
                #body
                #at
                #builder.jmp(::ferisc::isa::Cond::Always, #top) #chain .synthetic();
                #builder.bind(#end);
            },
        }
    }
}
