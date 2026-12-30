//! Procedural macros behind ferisc's Rust frontend. Use them through the
//! `ferisc` crate, which documents the language they accept.

mod check;
mod expand;
mod lower;
mod options;
mod parameter;
mod vocabulary;

use expand::{FunctionExpander, ProgramWriter};
use lower::BodyCompiler;
use options::{InlineProgram, ProgramOptions};
use proc_macro::TokenStream;
use proc_macro2::Span;
use syn::{Error, ItemFn, parse_macro_input};

/// Turns a function into one that builds a ferisc [`Program`].
///
/// See the `ferisc` crate documentation for the language.
#[proc_macro_attribute]
pub fn program(args: TokenStream, item: TokenStream) -> TokenStream {
    let options = parse_macro_input!(args as ProgramOptions);
    let function = parse_macro_input!(item as ItemFn);
    FunctionExpander::new(function)
        .and_then(|expander| expander.expand_program(&options))
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

/// Turns a function into a piece of program that `#[program]` functions and
/// other fragments inline by calling it.
///
/// See the `ferisc` crate documentation for the language.
#[proc_macro_attribute]
pub fn fragment(args: TokenStream, item: TokenStream) -> TokenStream {
    let function = parse_macro_input!(item as ItemFn);
    if !args.is_empty() {
        return Error::new(Span::call_site(), "`#[fragment]` takes no option")
            .into_compile_error()
            .into();
    }
    FunctionExpander::new(function)
        .map(|expander| expander.expand_fragment())
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

/// An expression that builds a [`Program`] from the statements it is given:
/// `code! { pull(); shift_out(pins, 8); }`. Program options come first, as
/// statements: `side_set = 1; out_count = 1;`.
#[proc_macro]
pub fn code(input: TokenStream) -> TokenStream {
    let InlineProgram { options, stmts } = parse_macro_input!(input as InlineProgram);
    let body = BodyCompiler::compile(&stmts, true);
    ProgramWriter::new("code!", &options, &[])
        .write(&body)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}
