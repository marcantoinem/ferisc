use super::body_compiler::BodyCompiler;
use super::modifiers::Modifiers;
use super::wait_condition::WaitCondition;
use crate::vocabulary::{OperandRole, Word};
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Expr, ExprCall};

/// Lowers a call: one instruction, or a fragment.
pub struct CallLowerer<'c> {
    compiler: &'c BodyCompiler,
    call: &'c ExprCall,
    /// The statement, methods and parentheses included.
    whole: &'c Expr,
}

impl<'c> CallLowerer<'c> {
    pub fn new(compiler: &'c BodyCompiler, call: &'c ExprCall, whole: &'c Expr) -> Self {
        CallLowerer {
            compiler,
            call,
            whole,
        }
    }

    pub fn lower(self, modifiers: &Modifiers) -> syn::Result<TokenStream> {
        let name =
            Word::from_call(self.call).map_or_else(String::new, |word| word.ident.to_string());
        if modifiers.has_fifo_option() && !matches!(name.as_str(), "push" | "pull") {
            return Err(Error::new_spanned(
                self.whole,
                "`if_full`, `if_empty` and `noblock` belong to `push()` and `pull()`",
            ));
        }
        let call = match name.as_str() {
            "set" => self.set()?,
            "shift_out" => self.shift_out()?,
            "shift_in" => self.shift_in()?,
            "push" => self.push(modifiers)?,
            "pull" => self.pull(modifiers)?,
            "wait" => self.wait()?,
            "irq_set" => self.irq_set()?,
            "irq_clear" => self.irq_clear()?,
            "nop" => self.nop()?,
            _ => return self.lower_other(&name, modifiers),
        };
        let (builder, at) = (self.compiler.builder(), self.compiler.at(self.whole));
        let chain = modifiers.to_chain();
        Ok(quote! { #at #builder.#call #chain; })
    }
}

impl<'c> CallLowerer<'c> {
    /// The arguments, when there are `N` of them.
    fn args<const N: usize>(&self, usage: &str) -> syn::Result<[&'c Expr; N]> {
        let args: Vec<&Expr> = self.call.args.iter().collect();
        args.try_into()
            .map_err(|_| Error::new_spanned(self.call, format!("expected `{usage}`")))
    }

    fn set(&self) -> syn::Result<TokenStream> {
        let [dest, value] = self.args("set(destination, value)")?;
        let dest = OperandRole::SET_DEST.to_operand(dest)?;
        Ok(quote!(set(#dest, #value)))
    }

    fn shift_out(&self) -> syn::Result<TokenStream> {
        let [dest, count] = self.args("shift_out(destination, bits)")?;
        let dest = OperandRole::OUT_DEST.to_operand(dest)?;
        Ok(quote!(out(#dest, #count)))
    }

    fn shift_in(&self) -> syn::Result<TokenStream> {
        let [source, count] = self.args("shift_in(source, bits)")?;
        let source = OperandRole::IN_SOURCE.to_operand(source)?;
        Ok(quote!(input(#source, #count)))
    }

    fn push(&self, modifiers: &Modifiers) -> syn::Result<TokenStream> {
        let [] = self.args("push()")?;
        if modifiers.if_empty() {
            return Err(Error::new_spanned(
                self.whole,
                "`push()` takes `.if_full()`; `.if_empty()` is for `pull()`",
            ));
        }
        let (if_full, block) = (modifiers.if_full(), !modifiers.noblock());
        Ok(quote!(push(#if_full, #block)))
    }

    fn pull(&self, modifiers: &Modifiers) -> syn::Result<TokenStream> {
        let [] = self.args("pull()")?;
        if modifiers.if_full() {
            return Err(Error::new_spanned(
                self.whole,
                "`pull()` takes `.if_empty()`; `.if_full()` is for `push()`",
            ));
        }
        let (if_empty, block) = (modifiers.if_empty(), !modifiers.noblock());
        Ok(quote!(pull(#if_empty, #block)))
    }

    fn wait(&self) -> syn::Result<TokenStream> {
        let [condition] = self.args("wait(pin(n) == level)")?;
        let WaitCondition {
            polarity,
            source,
            index,
        } = WaitCondition::from_expr(condition)?;
        Ok(quote!(wait(#polarity, #source, #index)))
    }

    fn irq_set(&self) -> syn::Result<TokenStream> {
        let [index] = self.args("irq_set(flag)")?;
        Ok(quote!(irq(false, #index)))
    }

    fn irq_clear(&self) -> syn::Result<TokenStream> {
        let [index] = self.args("irq_clear(flag)")?;
        Ok(quote!(irq(true, #index)))
    }

    fn nop(&self) -> syn::Result<TokenStream> {
        let [] = self.args("nop()")?;
        Ok(quote!(nop()))
    }

    /// The calls that are not one instruction.
    fn lower_other(&self, name: &str, modifiers: &Modifiers) -> syn::Result<TokenStream> {
        match name {
            "place" => self.lower_place(modifiers),
            "dec" | "jmp_pin" | "osr_empty" => Err(Error::new_spanned(
                self.call,
                format!("`{name}` is a condition: use it in `if`, `while` or `for`"),
            )),
            "reverse" | "pin" | "gpio" => Err(Error::new_spanned(
                self.call,
                format!("`{name}(..)` is not a statement"),
            )),
            "out" => Err(self.renamed("`out` is now `shift_out`")),
            "in_" => Err(self.renamed("`in_` is now `shift_in`")),
            "irq" => {
                Err(self.renamed("`irq` is now `irq_set`; `irq(n)` names a flag in `wait(irq(n))`"))
            }
            _ => self.lower_fragment(modifiers),
        }
    }

    fn renamed(&self, message: &str) -> Error {
        Error::new_spanned(&self.call.func, message)
    }

    fn lower_place(&self, modifiers: &Modifiers) -> syn::Result<TokenStream> {
        let [address] = self.args("place(address)")?;
        if !modifiers.is_empty() {
            return Err(Error::new_spanned(
                self.whole,
                "`place` is not an instruction: it takes no `side` or `delay`",
            ));
        }
        let (builder, at) = (self.compiler.builder(), self.compiler.at(self.whole));
        Ok(quote! { #at #builder.place(#address); })
    }

    fn lower_fragment(&self, modifiers: &Modifiers) -> syn::Result<TokenStream> {
        if !modifiers.is_empty() {
            return Err(Error::new_spanned(
                self.whole,
                "`side` and `delay` apply to one instruction, not to a fragment",
            ));
        }
        let (builder, call) = (self.compiler.builder(), self.call);
        Ok(quote! { ::ferisc::Fragment::emit(#call, #builder); })
    }
}
