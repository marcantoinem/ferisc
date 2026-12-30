//! The signature of a ferisc function.

use crate::vocabulary::Word;
use syn::{Error, FnArg, Pat, PatIdent, ReturnType, Signature};

/// Checks what `#[program]` and `#[fragment]` functions have in common.
pub struct SignatureChecker;

impl SignatureChecker {
    pub fn check(signature: &Signature) -> syn::Result<()> {
        if let ReturnType::Type(_, ty) = &signature.output {
            return Err(Error::new_spanned(
                ty,
                "a ferisc function describes instructions and returns nothing",
            ));
        }
        if let Some(token) = signature.asyncness {
            return Err(Error::new_spanned(
                token,
                "a ferisc function cannot be async",
            ));
        }
        let mut names = signature.inputs.iter().filter_map(name);
        match names.find(|pat| Word { ident: &pat.ident }.is_register()) {
            Some(PatIdent { ident, .. }) => Err(Error::new_spanned(
                ident,
                format!("`{ident}` is a state machine register, pick another parameter name"),
            )),
            None => Ok(()),
        }
    }
}

fn name(input: &FnArg) -> Option<&PatIdent> {
    match input {
        FnArg::Typed(typed) => match &*typed.pat {
            Pat::Ident(pat) => Some(pat),
            _ => None,
        },
        FnArg::Receiver(_) => None,
    }
}
