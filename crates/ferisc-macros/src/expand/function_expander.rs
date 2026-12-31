use super::ProgramWriter;
use super::signature_checker::SignatureChecker;
use crate::check::{LayoutChecker, TimingChecker};
use crate::lower::BodyCompiler;
use crate::options::{ProgramOptions, TimingSpec};
use crate::parameter::Parameter;
use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{Error, ItemFn};

/// Expands a function of the language to a Rust function.
pub struct FunctionExpander {
    function: ItemFn,
}

impl FunctionExpander {
    /// Takes a function whose signature the language allows.
    pub fn new(function: ItemFn) -> syn::Result<Self> {
        SignatureChecker::check(&function.sig)?;
        Ok(FunctionExpander { function })
    }

    /// A function that returns the `Program`. What is wrong with it whatever
    /// its parameters is a compile error.
    pub fn expand_program(&self, options: &ProgramOptions) -> syn::Result<TokenStream> {
        let ident = &self.function.sig.ident;
        let parameters = Parameter::from_function(&self.function);
        let body = BodyCompiler::compile(&self.function.block.stmts, true);
        let name = ident.to_string();
        let build = ProgramWriter::new(&name, options, &parameters).write(&body)?;
        let checked = self.check(options, &parameters, &body)?;
        let checked = checked
            .unwrap_or_else(|errors| errors.into_iter().map(Error::into_compile_error).collect());
        let head = self.head();
        let where_clause = &self.function.sig.generics.where_clause;
        Ok(quote! {
            #head -> ::ferisc::Program #where_clause #build
            #checked
        })
    }

    /// A function that returns a `Fragment`. It keeps the signature as written,
    /// so that an editor shows its parameters at a call; the builder comes with
    /// the call instead.
    pub fn expand_fragment(&self) -> TokenStream {
        let builder = BodyCompiler::builder_ident();
        let body = BodyCompiler::compile(&self.function.block.stmts, false);
        let head = self.head();
        let where_clause = &self.function.sig.generics.where_clause;
        quote! {
            #head -> impl ::ferisc::Fragment #where_clause {
                move |#builder: &mut ::ferisc::Builder| {
                    #[allow(unexpected_cfgs)] // the hints under `cfg(rust_analyzer)`
                    {
                        #body
                    }
                }
            }
        }
    }
}

impl FunctionExpander {
    /// The function up to its return type.
    fn head(&self) -> TokenStream {
        let ItemFn {
            attrs, vis, sig, ..
        } = &self.function;
        let (ident, generics, inputs) = (&sig.ident, &sig.generics, &sig.inputs);
        quote!(#(#attrs)* #vis fn #ident #generics (#inputs))
    }

    /// Checks the program now, as far as its parameters let it. What goes
    /// beside the function, or the errors.
    fn check(
        &self,
        options: &ProgramOptions,
        parameters: &[Parameter],
        body: &TokenStream,
    ) -> syn::Result<Result<TokenStream, Vec<Error>>> {
        let name = &self.function.sig.ident;
        let side_set = options.value_named("side_set");
        let errors = LayoutChecker::new(name, side_set).check(body);
        if !errors.is_empty() {
            return Ok(Err(errors));
        }
        let Some(spec) = TimingSpec::from_options(options)? else {
            return Ok(Ok(TokenStream::new()));
        };
        let checker = TimingChecker::new(name, side_set, parameters, &spec);
        Ok(checker.check(body).map(|count| self.checked_count(count)))
    }

    /// How many parameter sets were checked, in a hidden constant for the
    /// tests.
    fn checked_count(&self, count: usize) -> TokenStream {
        let (vis, name) = (&self.function.vis, &self.function.sig.ident);
        let constant = format!(
            "__FERISC_TIMING_CHECKED_{}",
            name.to_string().to_uppercase()
        );
        let constant = Ident::new(&constant, name.span());
        quote! {
            /// Parameter sets whose timing `#[program(timing(..))]` checked
            /// when this was compiled (0: checked at build time only).
            #[doc(hidden)]
            #vis const #constant: usize = #count;
        }
    }
}
