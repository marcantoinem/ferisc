//! Programs that cannot be built.

use super::evaluator::Evaluator;
use super::program_file::ProgramFile;
use crate::vocabulary::SourceTokens;
use proc_macro2::TokenStream;
use quote::quote;
use std::collections::HashMap;
use std::rc::Rc;
use syn::{Block, Error, Expr, Ident};

/// Checks a program whose layout is known at compile time.
pub struct LayoutChecker<'a> {
    name: &'a Ident,
    side_set: Option<&'a Expr>,
}

impl<'a> LayoutChecker<'a> {
    pub fn new(name: &'a Ident, side_set: Option<&'a Expr>) -> Self {
        LayoutChecker { name, side_set }
    }

    /// The errors of the program with this lowered `body`. Empty when it
    /// builds, or when the check cannot tell.
    pub fn check(&self, body: &TokenStream) -> Vec<Error> {
        // The macro already reported a problem.
        if SourceTokens::from_node(body).mentions_name("compile_error") {
            return Vec::new();
        }
        let Ok(block) = syn::parse2::<Block>(quote!({ #body })) else {
            return Vec::new();
        };
        let file = Rc::new(ProgramFile::from_call_site());
        let mut evaluator = Evaluator::new(file, HashMap::new(), false);
        let Ok(builder) = evaluator.evaluate_program(self.side_set, &block) else {
            return Vec::new();
        };
        let Err(error) = builder.finish() else {
            return Vec::new();
        };
        let messages = error.messages.iter();
        messages
            .map(|message| self.error(&evaluator, message))
            .collect()
    }
}

impl LayoutChecker<'_> {
    /// `message` at its statement, or at the name of the program.
    fn error(&self, evaluator: &Evaluator, message: &str) -> Error {
        let (span, rest) = evaluator
            .located(message)
            .unwrap_or((self.name.span(), message));
        Error::new(span, format!("ferisc program `{}`: {rest}", self.name))
    }
}
