//! `if`.

use super::body_compiler::BodyCompiler;
use super::condition::Condition;
use super::jump::Jump;
use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::spanned::Spanned;
use syn::{Block, Expr, ExprBlock, ExprIf, Stmt};

/// Lowers an `if` on a hardware condition to jumps, and leaves the others to
/// Rust.
pub struct IfLowerer<'c> {
    compiler: &'c mut BodyCompiler,
}

impl<'c> IfLowerer<'c> {
    pub fn new(compiler: &'c mut BodyCompiler) -> Self {
        IfLowerer { compiler }
    }

    pub fn lower(mut self, node: &ExprIf) -> syn::Result<TokenStream> {
        match Condition::from_expr(&node.cond)? {
            Some(condition) => self.lower_jumps(node, &condition),
            None => Ok(self.lower_build_time(node)),
        }
    }
}

impl IfLowerer<'_> {
    fn lower_build_time(&mut self, node: &ExprIf) -> TokenStream {
        let then = self.compiler.compile_block(&node.then_branch);
        let otherwise = else_block(node).map(|block| {
            let code = self.compiler.compile_block(&block);
            quote!(else #code)
        });
        let test = &node.cond;
        quote!(if #test #then #otherwise)
    }

    fn lower_jumps(&mut self, node: &ExprIf, condition: &Condition) -> syn::Result<TokenStream> {
        let then = &node.then_branch;
        let otherwise = else_block(node).unwrap_or_else(|| block_of(Vec::new()));
        // The hardware jumps when its condition holds; a negated test swaps
        // the branches.
        let (taken, fallthrough) = match condition.negated {
            false => (then, &otherwise),
            true => (&otherwise, then),
        };
        let test = &node.cond;
        let at = self.compiler.at_span(quote!(if #test), test.span());
        match Jump::from_block(taken) {
            Some((jump, whole)) => {
                let target = self.compiler.jump_target(jump, whole)?;
                Ok(self.lower_lone_jump(&at, condition, &target, fallthrough))
            }
            None => Ok(self.lower_branches(&at, condition, taken, fallthrough)),
        }
    }

    /// A branch that is one jump to `target` is the jump of the condition.
    fn lower_lone_jump(
        &mut self,
        at: &TokenStream,
        condition: &Condition,
        target: &Ident,
        fallthrough: &Block,
    ) -> TokenStream {
        let fallthrough = self.compiler.compile_block(fallthrough);
        let (builder, cond) = (self.compiler.builder(), &condition.cond);
        let chain = condition.modifiers.to_chain();
        quote! {
            #at #builder.jmp(#cond, #target) #chain;
            #fallthrough
        }
    }

    fn lower_branches(
        &mut self,
        at: &TokenStream,
        condition: &Condition,
        taken: &Block,
        fallthrough: &Block,
    ) -> TokenStream {
        let (then, end) = (self.compiler.next_label(), self.compiler.next_label());
        let fallthrough = self.compiler.compile_block(fallthrough);
        let taken = self.compiler.compile_block(taken);
        let (builder, cond) = (self.compiler.builder(), &condition.cond);
        let chain = condition.modifiers.to_chain();
        let side = condition.modifiers.to_side_chain();
        quote! {
            let #then = #builder.label();
            let #end = #builder.label();
            #at #builder.jmp(#cond, #then) #chain;
            #fallthrough
            #at #builder.jmp(::ferisc::isa::Cond::Always, #end) #side .synthetic();
            #builder.bind(#then);
            #taken
            #builder.bind(#end);
        }
    }
}

/// The `else` branch; `else if ..` is an `else` block holding that `if`.
fn else_block(node: &ExprIf) -> Option<Block> {
    let (_, otherwise) = node.else_branch.as_ref()?;
    match &**otherwise {
        Expr::Block(ExprBlock {
            label: None, block, ..
        }) => Some(block.clone()),
        other => Some(block_of(vec![Stmt::Expr(other.clone(), None)])),
    }
}

fn block_of(stmts: Vec<Stmt>) -> Block {
    Block {
        brace_token: Default::default(),
        stmts,
    }
}
