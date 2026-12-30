//! Programs that break their timing contract.

use super::evaluator::Evaluator;
use super::give_up::{Eval, GiveUp};
use super::parameter_sets::ParameterSets;
use super::program_file::ProgramFile;
use super::value::Value;
use crate::options::TimingSpec;
use crate::parameter::Parameter;
use crate::vocabulary::SourceTokens;
use ferisc_core::timing::{Contract, Violation};
use proc_macro2::TokenStream;
use quote::quote;
use std::collections::BTreeSet;
use std::rc::Rc;
use syn::{Block, Error, Expr, Ident};

/// Values of the parameters, by name.
type ParameterSet = [(String, Value)];

/// Checks a program with a timing contract: its body is run for every
/// parameter value its `assert!`s accept, and each program built is walked
/// against the contract.
pub struct TimingChecker<'a> {
    name: &'a Ident,
    side_set: Option<&'a Expr>,
    parameters: &'a [Parameter],
    spec: &'a TimingSpec,
}

impl<'a> TimingChecker<'a> {
    pub fn new(
        name: &'a Ident,
        side_set: Option<&'a Expr>,
        parameters: &'a [Parameter],
        spec: &'a TimingSpec,
    ) -> Self {
        TimingChecker {
            name,
            side_set,
            parameters,
            spec,
        }
    }

    /// How many parameter sets of the program with this lowered `body` keep
    /// the contract: all those it accepts, or 0 when the check cannot tell (a
    /// parameter of another type, an unknown operand, a fragment of another file...). The
    /// program is then checked each time it is built.
    ///
    /// A path that breaks the contract is an error on its statements, for the
    /// first values that show it.
    pub fn check(&self, body: &TokenStream) -> Result<usize, Vec<Error>> {
        // rust-analyzer expands macros as you type: leave the sweep to cargo.
        if std::env::var_os("RUST_ANALYZER_INTERNALS_DO_NOT_USE").is_some() {
            return Ok(0);
        }
        match self.sweep(body) {
            Ok(checked) => checked,
            Err(GiveUp) => Ok(0),
        }
    }
}

impl TimingChecker<'_> {
    fn sweep(&self, body: &TokenStream) -> Eval<Result<usize, Vec<Error>>> {
        if SourceTokens::from_node(body).mentions_name("compile_error") {
            return Err(GiveUp);
        }
        let block: Block = syn::parse2(quote!({ #body })).map_err(|_| GiveUp)?;
        let sets = ParameterSets::from_parameters(self.parameters, &block).ok_or(GiveUp)?;
        let file = Rc::new(ProgramFile::from_call_site());
        let mut checked = 0;
        for set in sets {
            match self.check_set(&file, &set, &block)? {
                Ok(count) => checked += count,
                Err(errors) => return Ok(Err(errors)),
            }
        }
        Ok(Ok(checked))
    }

    /// 1 when the program with these values keeps the contract, 0 when they
    /// are rejected or the program cannot be built with them.
    fn check_set(
        &self,
        file: &Rc<ProgramFile>,
        set: &ParameterSet,
        block: &Block,
    ) -> Eval<Result<usize, Vec<Error>>> {
        let mut evaluator = Evaluator::new(file.clone(), set.iter().cloned().collect(), true);
        let builder = match evaluator.evaluate_program(self.side_set, block) {
            Ok(builder) => builder,
            Err(GiveUp) if evaluator.is_rejected() => return Ok(Ok(0)),
            Err(GiveUp) => return Err(GiveUp),
        };
        let Ok((program, sources)) = builder.finish_with_sources() else {
            return Ok(Ok(0));
        };
        if evaluator.has_stand_ins() {
            return Err(GiveUp);
        }
        let contract = self.contract(file, set)?;
        let refusal = contract.certify(&program);
        Ok(refusal.map(|()| 1).map_err(|refusal| {
            let violations = refusal.violations.iter();
            violations
                .map(|violation| self.error(&evaluator, &contract, set, violation, &sources))
                .collect()
        }))
    }

    /// The contract, which sees integer and `bool` parameters as numbers.
    fn contract(&self, file: &Rc<ProgramFile>, set: &ParameterSet) -> Eval<Contract> {
        let numbers = set.iter().map(|(n, v)| (n.clone(), v.to_number()));
        let mut evaluator = Evaluator::new(file.clone(), numbers.collect(), true);
        let steps = evaluator.evaluate_steps(self.spec.steps.as_ref())?;
        let after_wait = evaluator.evaluate_steps(self.spec.after_wait.as_ref())?;
        Ok(Contract::from_steps(
            steps,
            after_wait,
            self.spec.data_dependent,
            self.spec.computed_jump,
        ))
    }

    /// `violation` at the statement where the path ends (the late event), or
    /// where it starts.
    fn error(
        &self,
        evaluator: &Evaluator,
        contract: &Contract,
        set: &ParameterSet,
        violation: &Violation,
        sources: &[&'static str],
    ) -> Error {
        let address = violation.path().last().copied().unwrap_or(0);
        let source = sources.get(address).copied();
        let span = source.and_then(|source| evaluator.span_of(source));
        Error::new(
            span.unwrap_or(self.name.span()),
            format!(
                "ferisc program `{}` breaks its timing contract{}: {} (steps = [{}], after_wait = [{}])",
                self.name,
                with_values(set),
                violation.describe(sources),
                listed(&contract.intervals),
                listed(&contract.after_wait),
            ),
        )
    }
}

fn listed(steps: &BTreeSet<u32>) -> String {
    let steps: Vec<_> = steps.iter().map(u32::to_string).collect();
    steps.join(", ")
}

/// ` with n = 1, on = true`, nothing without parameters.
fn with_values(set: &ParameterSet) -> String {
    let shown: Vec<_> = set
        .iter()
        .map(|(name, value)| match value {
            Value::Int(n) => format!("{name} = {n}"),
            Value::Bool(b) => format!("{name} = {b}"),
            _ => name.clone(),
        })
        .collect();
    match shown.is_empty() {
        true => String::new(),
        false => format!(" with {}", shown.join(", ")),
    }
}
