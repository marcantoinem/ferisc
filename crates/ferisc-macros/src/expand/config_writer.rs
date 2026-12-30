//! Statements that set the state machine up.

use crate::options::{OptionValue, ProgramOptions};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Expr, Ident};

/// Writes the options of a program to the `config` of its builder,
/// `__ferisc_program`.
pub struct ConfigWriter<'a> {
    options: &'a ProgramOptions,
}

impl<'a> ConfigWriter<'a> {
    pub fn new(options: &'a ProgramOptions) -> Self {
        ConfigWriter { options }
    }

    pub fn write(&self) -> TokenStream {
        let settings = [("shift", quote!(Shift)), ("coder", quote!(Coder))]
            .map(|(option, ty)| self.setting(option, &ty));
        let counts = ["out_count", "set_count"].map(|option| self.count(option));
        let (jmp_irq, wait_timeout) = (self.jmp_irq(), self.wait_timeout());
        quote! {
            #(#settings)*
            #(#counts)*
            #jmp_irq
            #wait_timeout
        }
    }
}

impl ConfigWriter<'_> {
    /// `shift` or `coder`, a value of the type `ty` of `ferisc::config`.
    fn setting(&self, option: &str, ty: &TokenStream) -> Option<TokenStream> {
        let field = field(option);
        let value = match self.options.option_named(option)? {
            // `Shift` and `Coder` are in scope in their values.
            OptionValue::Value(value) => quote! {{
                #[allow(unused_imports)]
                use ::ferisc::config::{Coder, Shift};
                #value
            }},
            OptionValue::Fields(fields) => {
                changed_default(ty, fields.iter().map(|(f, v)| setting_field(f, v.as_ref())))
            }
        };
        Some(quote!(__ferisc_program.config_mut().#field = #value;))
    }

    fn count(&self, option: &str) -> Option<TokenStream> {
        let (field, value) = (field(option), self.options.value_named(option)?);
        Some(quote! {
            let __ferisc_value = __ferisc_program.config_value(#value, #option);
            __ferisc_program.config_mut().#field = __ferisc_value;
        })
    }

    fn jmp_irq(&self) -> Option<TokenStream> {
        let value = self.options.value_named("jmp_irq")?;
        Some(quote! {
            let __ferisc_value = __ferisc_program.config_value(#value, "jmp_irq");
            __ferisc_program.config_mut().jmp_irq = ::core::option::Option::Some(__ferisc_value);
        })
    }

    fn wait_timeout(&self) -> Option<TokenStream> {
        let value = self.options.value_named("wait_timeout")?;
        Some(quote! {
            __ferisc_program.config_mut().wait_timeout = #value;
        })
    }
}

fn field(option: &str) -> Ident {
    Ident::new(option, Span::call_site())
}

/// The default of `ty` after `changes`.
fn changed_default(ty: &TokenStream, changes: impl Iterator<Item = TokenStream>) -> TokenStream {
    quote! {{
        let mut __ferisc_setting = ::ferisc::config::#ty::default();
        #(#changes)*
        __ferisc_setting
    }}
}

/// One field changed; a field alone means `true`.
fn setting_field(field: &Ident, value: Option<&Expr>) -> TokenStream {
    let value = value.map_or_else(|| quote!(true), |value| quote!(#value));
    // `tx_link = n` names the source: the field is an Option.
    match field == "tx_link" {
        true => quote!(__ferisc_setting.#field = ::core::option::Option::Some(#value);),
        false => quote!(__ferisc_setting.#field = #value;),
    }
}
