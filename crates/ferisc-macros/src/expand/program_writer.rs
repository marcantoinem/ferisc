use super::config_writer::ConfigWriter;
use crate::lower::BodyCompiler;
use crate::options::{ProgramOptions, TimingSpec};
use crate::parameter::Parameter;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Expr, Ident};

/// Writes the code that builds one program and checks its timing contract.
pub struct ProgramWriter<'a> {
    /// Name of the program, for its panic messages.
    name: &'a str,
    options: &'a ProgramOptions,
    parameters: &'a [Parameter],
}

impl<'a> ProgramWriter<'a> {
    pub fn new(name: &'a str, options: &'a ProgramOptions, parameters: &'a [Parameter]) -> Self {
        ProgramWriter {
            name,
            options,
            parameters,
        }
    }

    /// The expression, for the lowered `body` of the program.
    pub fn write(&self, body: &TokenStream) -> syn::Result<TokenStream> {
        let name = self.name;
        let builder = BodyCompiler::builder_ident();
        let spec = TimingSpec::from_options(self.options)?;
        let certify = spec.map(|spec| self.certify(&spec));
        let side_set = self.options.value_named("side_set");
        let side_set = side_set.map_or_else(|| quote!(0u8), |value| quote!(#value));
        let config = ConfigWriter::new(self.options).write();
        // Option names point at their documentation, for hover in an editor.
        let hints = self
            .options
            .names()
            .map(|name| quote!(let _ = ::ferisc::builtins::options::#name;));
        Ok(quote! {{
            { #(#hints)* }
            let mut __ferisc_program = ::ferisc::Builder::new(#side_set);
            #config
            #[allow(unexpected_cfgs)] // the hints under `cfg(rust_analyzer)`
            {
                let #builder: &mut ::ferisc::Builder = &mut __ferisc_program;
                #body
            }
            match __ferisc_program.finish_with_sources() {
                ::core::result::Result::Ok((program, __ferisc_sources)) => {
                    #certify
                    let _ = __ferisc_sources;
                    program
                }
                ::core::result::Result::Err(error) => {
                    ::core::panic!("ferisc program `{}::{}`:\n{}", ::core::module_path!(), #name, error)
                }
            }
        }})
    }
}

impl ProgramWriter<'_> {
    /// The timing contract, checked on every build.
    fn certify(&self, spec: &TimingSpec) -> TokenStream {
        let (name, contract) = (self.name, self.contract(spec));
        quote! {
            if let ::core::result::Result::Err(refusal) = #contract.certify(&program) {
                let reasons: ::std::vec::Vec<::std::string::String> = refusal
                    .violations
                    .iter()
                    .map(|v| ::std::format!("  - {}", v.describe(&__ferisc_sources)))
                    .collect();
                ::core::panic!(
                    "ferisc program `{}::{}` breaks its timing contract:\n{}",
                    ::core::module_path!(),
                    #name,
                    reasons.join("\n")
                )
            }
        }
    }

    /// The `Contract` of `spec`, with each integer or `bool` parameter a
    /// `u32`.
    fn contract(&self, spec: &TimingSpec) -> TokenStream {
        let numbers = self.parameters.iter().filter(|p| p.kind.is_some());
        let shadows = numbers.map(|p| shadow(&p.name));
        let (steps, after_wait) = (
            step_list(spec.steps.as_ref()),
            step_list(spec.after_wait.as_ref()),
        );
        let (data_dependent, computed_jump) = (spec.data_dependent, spec.computed_jump);
        quote! {{
            #(#shadows)*
            ::ferisc::timing::Contract::from_steps::<u32>(#steps, #after_wait, #data_dependent, #computed_jump)
        }}
    }
}

fn shadow(name: &Ident) -> TokenStream {
    quote!(#[allow(unused_variables)] let #name = #name as u32;)
}

fn step_list(expr: Option<&Expr>) -> TokenStream {
    match expr {
        Some(expr) => quote!(#expr),
        None => quote!([0u32; 0]),
    }
}
