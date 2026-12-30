//! The loader's check.

use super::contract_text::ContractText;
use crate::answer::BuildAnswer;
use crate::rules::Duration;
use ferisc::Program;
use ferisc::timing::{Contract, Refusal, Timing};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Checks the program of a state machine against a contract, without
/// running it.
pub struct ContractChecker<'a> {
    build: Option<&'a BuildAnswer>,
}

impl<'a> ContractChecker<'a> {
    /// `build`: what the state machine runs, if anything.
    pub fn new(build: Option<&'a BuildAnswer>) -> Self {
        ContractChecker { build }
    }

    /// `{ok, got, note, accept, path}`: `path` is the addresses of the first
    /// violation, `accept` the contract that the program meets.
    pub fn check(&self, text: &ContractText) -> Value {
        let Some(program) = self.build.and_then(BuildAnswer::to_program) else {
            return json!({"ok": false, "got": "", "note": "this state machine runs nothing"});
        };
        let timing = Timing::from_program(&program);
        let mut answer = match text.as_str() {
            "" => no_contract(&timing),
            _ => judged(&program, &timing, text.to_contract()),
        };
        answer["got"] = self.describe(&timing).into();
        answer
    }
}

impl ContractChecker<'_> {
    fn describe(&self, timing: &Timing) -> String {
        let after_wait = timing
            .after_wait
            .first()
            .map(|_| format!("; after a wait: {}", self.steps(&timing.after_wait)));
        let data_gap = timing
            .data_dependent
            .then_some("; a loop with no event (a gap set by data)");
        format!(
            "steps between events: {}{}{}",
            self.steps(&timing.intervals),
            after_wait.unwrap_or_default(),
            data_gap.unwrap_or_default()
        )
    }

    /// Step counts, each with its time.
    fn steps(&self, step_counts: &BTreeSet<u32>) -> String {
        let step_cycles = self.build.map_or(1, BuildAnswer::step_cycles);
        let to_text = |count: &u32| {
            format!(
                "{count} ({})",
                Duration::from_cycles(f64::from(count * step_cycles))
            )
        };
        step_counts
            .iter()
            .map(to_text)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn no_contract(timing: &Timing) -> Value {
    json!({
        "ok": false, "accept": ContractText::from_timing(timing).as_str(),
        "note": "no contract yet: Accept takes the timing this program has",
    })
}

fn judged(program: &Program, timing: &Timing, contract: Result<Contract, String>) -> Value {
    match contract.map(|contract| contract.certify(program)) {
        Err(unreadable) => json!({"ok": false, "note": unreadable}),
        Ok(Ok(())) => json!({"ok": true, "note": "certified: every path keeps the contract"}),
        Ok(Err(refusal)) => refused(&refusal, timing),
    }
}

fn refused(refusal: &Refusal, timing: &Timing) -> Value {
    let first = &refusal.violations[0];
    let more = match refusal.violations.len() - 1 {
        0 => String::new(),
        count => format!(", and {count} more"),
    };
    json!({
        "ok": false, "path": first.path(), "accept": ContractText::from_timing(timing).as_str(),
        "note": format!("refused: {first}{more}"),
    })
}

#[cfg(test)]
mod tests {
    use super::super::program_delayer::ProgramDelayer;
    use super::*;
    use ferisc::asm::Listing;
    use ferisc::programs::uart;

    fn answer(program: &Program) -> BuildAnswer {
        BuildAnswer::from_program(program, 1, Default::default())
    }

    fn check(build: &BuildAnswer, text: &str) -> Value {
        ContractChecker::new(Some(build)).check(&ContractText::from_text(text))
    }

    #[test]
    fn a_program_that_keeps_its_contract_is_certified() {
        let checked = check(&answer(&uart::tx(8)), "8");
        assert_eq!(checked["ok"], true, "{checked}");
        assert_eq!(checked["got"], "steps between events: 8 (266.7 ns)");
    }

    #[test]
    fn a_late_program_is_refused_where_it_is_late() {
        let program = uart::tx(8);
        let delayed = ProgramDelayer::new(program)
            .delay()
            .expect("room for a delay");
        let late = Listing::from_text(delayed.listing)
            .assemble()
            .expect("the listing assembles");
        let checked = check(&answer(&late), "8");
        assert_eq!(checked["ok"], false);
        let note = checked["note"].as_str().expect("a note");
        assert!(note.starts_with("refused: events 9 steps apart"), "{note}");
        let path = checked["path"].as_array().expect("a path");
        assert!(
            path.iter().any(|address| *address == delayed.address),
            "{checked}"
        );
    }

    #[test]
    fn with_no_contract_the_timing_is_proposed() {
        assert_eq!(check(&answer(&uart::tx(8)), " ")["accept"], "8");
    }

    #[test]
    fn a_contract_that_does_not_read_is_no_pass() {
        let checked = check(&answer(&uart::tx(8)), "8; x");
        assert_eq!(checked["ok"], false);
        assert_eq!(checked["note"], "'x' is not a step count");
    }

    #[test]
    fn an_idle_state_machine_has_nothing_to_check() {
        let checked = ContractChecker::new(None).check(&ContractText::from_text("8"));
        assert_eq!(checked["note"], "this state machine runs nothing");
    }
}
