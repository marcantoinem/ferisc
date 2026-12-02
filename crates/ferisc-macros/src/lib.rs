//! Procedural macros behind ferisc's Rust frontend. Use them through the
//! `ferisc` crate, which documents the language they accept.

mod compile;

use proc_macro::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Block, Expr, FnArg, Ident, ItemFn, Pat, ReturnType, Stmt, Token};

/// `#[program]` and `#[program(side_set = n)]`.
struct ProgramArgs {
    side_set: Option<Expr>,
}

impl Parse for ProgramArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut side_set = None;
        while !input.is_empty() {
            let name: Ident = input.parse()?;
            if name != "side_set" {
                return Err(syn::Error::new(name.span(), "unknown option, expected `side_set = n`"));
            }
            input.parse::<Token![=]>()?;
            side_set = Some(input.parse()?);
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(ProgramArgs { side_set })
    }
}

/// Body of `code!`: an optional `side_set = n;` then statements.
struct Inline {
    side_set: Option<Expr>,
    stmts: Vec<Stmt>,
}

impl Parse for Inline {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut side_set = None;
        if input.peek(Ident) && input.peek2(Token![=]) && !input.peek2(Token![==]) {
            let name: Ident = input.fork().parse()?;
            if name == "side_set" {
                input.parse::<Ident>()?;
                input.parse::<Token![=]>()?;
                side_set = Some(input.parse()?);
                input.parse::<Token![;]>()?;
            }
        }
        Ok(Inline { side_set, stmts: Block::parse_within(input)? })
    }
}

fn check_signature(function: &ItemFn) -> syn::Result<()> {
    let signature = &function.sig;
    if let ReturnType::Type(_, ty) = &signature.output {
        return Err(syn::Error::new_spanned(ty, "a ferisc function describes instructions and returns nothing"));
    }
    if let Some(token) = signature.asyncness {
        return Err(syn::Error::new_spanned(token, "a ferisc function cannot be async"));
    }
    for input in &signature.inputs {
        if let FnArg::Typed(typed) = input
            && let Pat::Ident(pat) = &*typed.pat
            && compile::is_register(&pat.ident)
        {
            return Err(syn::Error::new_spanned(
                &pat.ident,
                format!("`{}` is a state machine register, pick another parameter name", pat.ident),
            ));
        }
    }
    Ok(())
}

fn program_expr(name: &str, side_set: Option<Expr>, stmts: &[Stmt]) -> syn::Result<proc_macro2::TokenStream> {
    let builder = compile::builder_ident();
    let body = compile::body(stmts, true)?;
    let side_set = side_set.map_or_else(|| quote!(0u8), |expr| quote!(#expr));
    Ok(quote! {{
        let mut __ferisc_program = ::ferisc::Builder::new(#side_set);
        {
            let #builder: &mut ::ferisc::Builder = &mut __ferisc_program;
            #body
        }
        match __ferisc_program.finish() {
            ::core::result::Result::Ok(program) => program,
            ::core::result::Result::Err(error) => {
                ::core::panic!("ferisc program `{}::{}`:\n{}", ::core::module_path!(), #name, error)
            }
        }
    }})
}

/// Turns a function into one that builds a ferisc [`Program`].
///
/// See the `ferisc` crate documentation for the language.
#[proc_macro_attribute]
pub fn program(args: TokenStream, item: TokenStream) -> TokenStream {
    let args = syn::parse_macro_input!(args as ProgramArgs);
    let function = syn::parse_macro_input!(item as ItemFn);
    let expand = || -> syn::Result<proc_macro2::TokenStream> {
        check_signature(&function)?;
        let ItemFn { attrs, vis, sig, block } = &function;
        let body = program_expr(&sig.ident.to_string(), args.side_set.clone(), &block.stmts)?;
        let (ident, generics, inputs) = (&sig.ident, &sig.generics, &sig.inputs);
        let where_clause = &sig.generics.where_clause;
        Ok(quote! {
            #(#attrs)*
            #vis fn #ident #generics (#inputs) -> ::ferisc::Program #where_clause #body
        })
    };
    expand().unwrap_or_else(syn::Error::into_compile_error).into()
}

/// Turns a function into a piece of program that `#[program]` functions and
/// other fragments inline by calling it.
///
/// See the `ferisc` crate documentation for the language.
#[proc_macro_attribute]
pub fn fragment(args: TokenStream, item: TokenStream) -> TokenStream {
    let function = syn::parse_macro_input!(item as ItemFn);
    let expand = || -> syn::Result<proc_macro2::TokenStream> {
        if !args.is_empty() {
            return Err(syn::Error::new(proc_macro2::Span::call_site(), "`#[fragment]` takes no option"));
        }
        check_signature(&function)?;
        let ItemFn { attrs, vis, sig, block } = &function;
        let builder = compile::builder_ident();
        let body = compile::body(&block.stmts, false)?;
        let (ident, generics, inputs) = (&sig.ident, &sig.generics, &sig.inputs);
        let where_clause = &sig.generics.where_clause;
        let comma = (!inputs.is_empty() && !inputs.trailing_punct()).then(|| quote!(,));
        Ok(quote! {
            #(#attrs)*
            #vis fn #ident #generics (#inputs #comma #builder: &mut ::ferisc::Builder) #where_clause {
                #body
            }
        })
    };
    expand().unwrap_or_else(syn::Error::into_compile_error).into()
}

/// An expression that builds a [`Program`] from the statements it is given:
/// `code! { pull(); out(pins, 8); }`. Start with `side_set = n;` to use
/// side-set.
#[proc_macro]
pub fn code(input: TokenStream) -> TokenStream {
    let Inline { side_set, stmts } = syn::parse_macro_input!(input as Inline);
    program_expr("code!", side_set, &stmts).unwrap_or_else(syn::Error::into_compile_error).into()
}
