//! A pin against a reference waveform.

use crate::rules::Duration;
use crate::trace::{CycleSpan, LevelDifference, LevelReader, Row, Waveform};
use serde_json::{Value, json};

/// Checks the levels of a row over the run, cycle by cycle, over what both
/// the run and the reference cover.
pub struct WaveChecker {
    wave: Waveform,
    begin_cycle: u64,
}

impl WaveChecker {
    pub fn new(levels: &impl LevelReader, row: Row, run: CycleSpan) -> Self {
        WaveChecker {
            wave: Waveform::from_levels(levels, row, run),
            begin_cycle: run.begin_cycle,
        }
    }

    /// `{ok, title, expected, got, accept, note, at}`; `at` is the cycle of
    /// the first difference.
    pub fn check(&self, reference: &Waveform) -> Value {
        let difference = self.wave.first_difference(reference);
        let note = match difference {
            _ if reference.is_empty() => {
                "no reference yet: accept records this waveform".to_string()
            }
            Some(difference) => difference_text(difference),
            None => String::new(),
        };
        json!({
            "ok": !reference.is_empty() && difference.is_none(), "title": "waveform",
            "expected": reference.to_label(), "got": self.wave.to_label(),
            "accept": self.wave.to_source(), "note": note,
            "at": difference.map(|difference| self.begin_cycle + difference.offset_cycles),
        })
    }
}

fn difference_text(difference: LevelDifference) -> String {
    let LevelDifference {
        offset_cycles,
        level,
    } = difference;
    let after_us = Duration::from_cycles(offset_cycles as f64).to_microseconds();
    let expected = 1 - level;
    format!(
        "differs {after_us:.2} µs after the start (cycle {offset_cycles}): {level}, expected {expected}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::RunLevelReader;

    /// High 10 cycles, low 20, from cycle 100.
    fn check(reference: &[u32]) -> Value {
        let levels = RunLevelReader::new(&[(8, &[(0, 100), (1, 10), (0, 20)])]);
        let checker = WaveChecker::new(&levels, Row::from_id(8), CycleSpan::new(100, 130));
        checker.check(&Waveform::from_words(reference))
    }

    #[test]
    fn the_reference_passes() {
        assert_eq!(check(&[1, 10, 0, 15])["ok"], true);
    }

    #[test]
    fn the_first_difference_has_its_cycle() {
        let checked = check(&[1, 16, 0, 14]);
        assert_eq!(
            (&checked["ok"], &checked["at"]),
            (&json!(false), &json!(110))
        );
        let note = "differs 0.17 µs after the start (cycle 10): 0, expected 1";
        assert_eq!(checked["note"], note);
    }

    #[test]
    fn with_no_reference_the_wave_is_proposed() {
        let checked = check(&[]);
        assert_eq!(
            (&checked["ok"], &checked["accept"]),
            (&json!(false), &json!("1 10, 0 20"))
        );
    }
}
