//! The check of a run against a text of rules.

use super::rule::Rule;
use super::rule_evaluator::RuleEvaluator;
use super::rule_parser::RuleParser;
use super::rule_proposer::RuleProposer;
use crate::trace::{CycleSpan, LevelReader, Row};
use serde_json::{Value, json};

/// Checks rules on the levels of a run.
pub struct RuleChecker<'a, L: LevelReader> {
    levels: &'a L,
    /// The pin of the rules that name none.
    row: Option<Row>,
    run: CycleSpan,
}

impl<'a, L: LevelReader> RuleChecker<'a, L> {
    /// `levels` should also have the cycle before `run`, for an edge at its
    /// start.
    pub fn new(levels: &'a L, row: Option<Row>, run: CycleSpan) -> Self {
        RuleChecker { levels, row, run }
    }

    /// `{ok, got, note, rules, at, span}`: `rules` is what each found, `at`
    /// and `span` the first interval out; with no rule, `accept` proposes
    /// some.
    pub fn check(&self, text: &str) -> Value {
        match RuleParser::new(self.row).parse(text) {
            Ok(rules) if rules.is_empty() => self.proposal(),
            Ok(rules) => self.judge(&rules),
            Err(note) => json!({"ok": false, "got": "", "note": note, "rules": [], "at": null}),
        }
    }
}

impl<L: LevelReader> RuleChecker<'_, L> {
    fn proposal(&self) -> Value {
        let propose = |row| RuleProposer::new(self.levels, row, self.run).propose();
        json!({
            "ok": false, "got": "", "rules": [], "at": null,
            "note": "no rule yet: Accept proposes the times this run gave",
            "accept": self.row.map(propose),
        })
    }

    fn judge(&self, rules: &[Rule]) -> Value {
        let evaluator = RuleEvaluator::new(self.levels, self.run);
        let verdicts: Vec<_> = rules.iter().map(|rule| evaluator.evaluate(rule)).collect();
        let first_broken = verdicts.iter().find(|verdict| !verdict.is_kept);
        let miss = first_broken.and_then(|verdict| verdict.miss);
        json!({
            "ok": first_broken.is_none(),
            "got": format!(
                "{} of {} hold",
                verdicts.iter().filter(|verdict| verdict.is_kept).count(),
                rule_count_text(verdicts.len())
            ),
            "note": first_broken.map_or("", |verdict| &verdict.text),
            "at": miss.map(|miss| miss.begin_cycle),
            "span": miss.map(|miss| [miss.begin_cycle, miss.end_cycle]),
            "rules": verdicts.iter().map(|verdict| verdict.to_value()).collect::<Vec<_>>(),
        })
    }
}

fn rule_count_text(count: usize) -> String {
    match count {
        1 => "1 rule".to_string(),
        _ => format!("{count} rules"),
    }
}

#[cfg(test)]
mod tests {
    use super::super::rule_proposer::RuleProposer;
    use super::*;
    use crate::trace::RunLevelReader;

    const GPIO_8: i64 = 8;
    const RUN: CycleSpan = CycleSpan {
        begin_cycle: 50,
        end_cycle: 300,
    };

    /// GPIO 8: high 10 cycles from cycle 100, low 20, high 12, low 20, high 10.
    fn pin() -> RunLevelReader {
        let runs = [
            (0, 100),
            (1, 10),
            (0, 20),
            (1, 12),
            (0, 20),
            (1, 10),
            (0, 1),
        ];
        RunLevelReader::new(&[(GPIO_8, &runs)])
    }

    fn check(text: &str) -> Value {
        RuleChecker::new(&pin(), Some(Row::from_id(GPIO_8)), RUN).check(text)
    }

    #[test]
    fn a_run_that_keeps_every_rule_passes() {
        let checked = check("high 10..12; low = 20; period 30..32; edges = 6");
        assert_eq!(checked["ok"], true, "{checked}");
        assert_eq!(checked["got"], "4 of 4 rules hold");
        assert_eq!(checked["rules"][0]["text"], "166.7..200 ns over 3");
        assert_eq!(checked["rules"][3]["text"], "6 edges");
    }

    #[test]
    fn the_first_miss_is_found() {
        let checked = check("high <= 11");
        assert_eq!(checked["ok"], false);
        assert_eq!(checked["at"], 130);
        assert_eq!(checked["span"], json!([130, 142]));
        let note = "200 ns at 1.333 µs after the start, needs ≤ 183.3 ns (1 of 3 out)";
        assert_eq!(checked["note"], note);
    }

    #[test]
    fn a_wrong_count_has_no_place() {
        let checked = check("rises = 2");
        assert_eq!(checked["note"], "3 edges, needs = 2");
        assert_eq!(checked["at"], Value::Null);
    }

    #[test]
    fn a_pulse_cut_by_the_end_of_the_run_is_not_one() {
        let cut = CycleSpan::new(RUN.begin_cycle, 170);
        let checked = RuleChecker::new(&pin(), Some(Row::from_id(GPIO_8)), cut).check("high > 1");
        assert_eq!(checked["rules"][0]["text"], "166.7..200 ns over 2");
    }

    #[test]
    fn a_rule_about_one_occurrence_does_not_count() {
        let checked = check("longest high <= 12; shortest low = 20; T0H, T1H: max high 1..10");
        assert_eq!(checked["rules"][0]["text"], "200 ns");
        assert_eq!(checked["rules"][1]["text"], "333.3 ns");
        let out = "T0H, T1H: 200 ns at 1.333 µs after the start, needs 16.7..166.7 ns";
        assert_eq!(checked["rules"][2]["text"], out);
    }

    #[test]
    fn a_pin_that_does_nothing_breaks_a_time_rule() {
        assert_eq!(
            check("gpio9 high > 1")["rules"][0]["text"],
            "never seen in the run"
        );
    }

    #[test]
    fn an_interval_goes_from_one_pin_to_another() {
        let cs_n: [(u32, u64); 3] = [(1, 100), (0, 300), (1, 1)];
        let sck: [(u32, u64); 5] = [(0, 130), (1, 20), (0, 20), (1, 20), (0, 1)];
        let levels = RunLevelReader::new(&[(201, &cs_n), (200, &sck)]);
        let checker = RuleChecker::new(&levels, None, CycleSpan::new(10, 500));
        let checked = checker.check("setup: cs- -> sck+ >= 500ns; hold: sck- -> cs+ >= 3us");
        assert_eq!(checked["ok"], true, "{checked}");
        assert_eq!(checked["rules"][0]["text"], "setup: 500 ns over 1");
    }

    #[test]
    fn a_rule_that_does_not_read_is_no_pass() {
        let checked = check("high");
        assert_eq!(checked["ok"], false);
        assert!(
            checked["note"]
                .as_str()
                .is_some_and(|note| note.contains("a limit is missing"))
        );
    }

    #[test]
    fn with_no_rule_one_that_passes_is_proposed() {
        let accept = check("  ")["accept"].clone();
        assert_eq!(accept, "high 166ns..200ns; low 333ns..334ns");
        assert_eq!(check(accept.as_str().expect("rules"))["ok"], true);
    }

    #[test]
    fn a_pin_with_no_whole_pulse_is_proposed_its_edge_count() {
        let before = CycleSpan::new(50, 105);
        let proposer = RuleProposer::new(&pin(), Row::from_id(GPIO_8), before);
        assert_eq!(proposer.propose(), "edges = 1");
    }
}
