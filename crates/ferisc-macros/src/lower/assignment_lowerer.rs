//! `x = 3;`, `isr = !osr;`

use super::body_compiler::BodyCompiler;
use super::modifiers::Modifiers;
use crate::vocabulary::{ExprView, OperandRole, Register, SourceTokens, Word};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Error, Expr, ExprAssign, UnOp};

/// Lowers an assignment to a register: a `mov`, or a `set` of `x` or `y`.
pub struct AssignmentLowerer<'c> {
    compiler: &'c BodyCompiler,
}

impl<'c> AssignmentLowerer<'c> {
    pub fn new(compiler: &'c BodyCompiler) -> Self {
        AssignmentLowerer { compiler }
    }

    /// Lowers `node`, which is the statement `whole`.
    pub fn lower(
        self,
        node: &ExprAssign,
        whole: &Expr,
        modifiers: &Modifiers,
    ) -> syn::Result<TokenStream> {
        let Some(dest) = ExprView::new(&node.left).register() else {
            return Err(Error::new_spanned(
                &node.left,
                "only registers can be assigned: x, y, pins, pc, isr, osr",
            ));
        };
        let call = match mov_source(&node.right) {
            Some((op, source)) => mov(node, dest, op, source)?,
            None => set(node, dest)?,
        };
        let (at, chain) = (self.compiler.at(whole), modifiers.to_chain());
        let builder = self.compiler.builder();
        Ok(quote! { #at #builder.#call #chain; })
    }
}

/// The register that `value` reads, and the operation of `ferisc::isa::MovOp`
/// on it: `!r` and `reverse(r)` are the two of the hardware.
fn mov_source(value: &Expr) -> Option<(&'static str, &Expr)> {
    match value {
        Expr::Unary(unary) if matches!(unary.op, UnOp::Not(_)) => ExprView::new(&unary.expr)
            .register()
            .map(|_| ("Invert", &*unary.expr)),
        Expr::Call(call) if call.args.len() == 1 => Word::from_call(call)
            .filter(|word| word.ident == "reverse")
            .map(|_| ("Reverse", &call.args[0])),
        other => ExprView::new(other).register().map(|_| ("None", other)),
    }
}

fn mov(node: &ExprAssign, dest: Register, op: &str, source: &Expr) -> syn::Result<TokenStream> {
    let dest = OperandRole::MOV_DEST.to_variant(dest, &node.left)?;
    let source = OperandRole::MOV_SOURCE.to_operand(source)?;
    let op = format_ident!("{op}");
    Ok(quote!(mov(#dest, ::ferisc::isa::MovOp::#op, #source)))
}

/// A build-time value.
fn set(node: &ExprAssign, dest: Register) -> syn::Result<TokenStream> {
    let value = &node.right;
    if SourceTokens::from_node(value).mentions_register() {
        return Err(Error::new_spanned(
            value,
            "the state machine cannot compute this: a register takes a build-time value, \
             another register, `!register` or `reverse(register)`",
        ));
    }
    if !matches!(dest, Register::X | Register::Y) {
        let dest = dest.as_str();
        return Err(Error::new_spanned(
            &node.left,
            format!(
                "`{dest}` cannot take a build-time value this way; write `set({dest}, n)` for the \
                 SET pin group, or assign a register"
            ),
        ));
    }
    let dest = OperandRole::SET_DEST.to_variant(dest, &node.left)?;
    Ok(quote!(set(#dest, #value)))
}
