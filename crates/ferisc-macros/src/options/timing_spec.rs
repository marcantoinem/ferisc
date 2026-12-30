//! The timing contract as written.

use super::{OptionValue, ProgramOptions};
use proc_macro2::Span;
use syn::{Error, Expr, ExprLit, Ident, Lit};

/// The fields of `timing(..)`.
#[derive(Default)]
pub struct TimingSpec {
    /// Allowed step counts between two events, an array expression.
    pub steps: Option<Expr>,
    /// Allowed step counts after a `wait`, an array expression.
    pub after_wait: Option<Expr>,
    pub data_dependent: bool,
    pub computed_jump: bool,
}

impl TimingSpec {
    /// The contract of a program, `None` without a `timing` option.
    pub fn from_options(options: &ProgramOptions) -> syn::Result<Option<Self>> {
        match options.option_named("timing") {
            Some(OptionValue::Fields(fields)) => Self::from_fields(fields).map(Some),
            Some(OptionValue::Value(_)) => Err(Error::new(
                Span::call_site(),
                "write `timing(steps = [..], after_wait = [..], data_dependent, computed_jump)`",
            )),
            None => Ok(None),
        }
    }

    fn from_fields(fields: &[(Ident, Option<Expr>)]) -> syn::Result<Self> {
        let mut spec = TimingSpec::default();
        for (field, value) in fields {
            match field.to_string().as_str() {
                "steps" => spec.steps = value.clone(),
                "after_wait" => spec.after_wait = value.clone(),
                "data_dependent" => spec.data_dependent = flag(value.as_ref())?,
                "computed_jump" => spec.computed_jump = flag(value.as_ref())?,
                _ => unreachable!("fields are checked when parsed"),
            }
        }
        Ok(spec)
    }
}

fn flag(value: Option<&Expr>) -> syn::Result<bool> {
    match value {
        None => Ok(true),
        Some(Expr::Lit(ExprLit {
            lit: Lit::Bool(flag),
            ..
        })) => Ok(flag.value),
        Some(other) => Err(Error::new_spanned(other, "write `true` or `false`")),
    }
}
