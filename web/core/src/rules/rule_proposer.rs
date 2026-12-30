//! Rules as a start.

use super::duration::Duration;
use crate::trace::{CycleSpan, EdgeList, LevelReader, Row};

/// Proposes rules for a pin from what it did in a run.
pub struct RuleProposer {
    edges: EdgeList,
}

impl RuleProposer {
    pub fn new(levels: &impl LevelReader, row: Row, run: CycleSpan) -> Self {
        RuleProposer {
            edges: EdgeList::from_levels(levels, row, run),
        }
    }

    /// Rules that the run keeps: the high and low times of the pin, or its
    /// edge count when it has no whole pulse.
    pub fn propose(&self) -> String {
        let rules: Vec<String> = [("high", 1), ("low", 0)]
            .into_iter()
            .filter_map(|(measure, level)| Some(format!("{measure} {}", self.pulse_range(level)?)))
            .collect();
        match rules.is_empty() {
            true => format!("edges = {}", self.edges.as_slice().len()),
            false => rules.join("; "),
        }
    }
}

impl RuleProposer {
    fn pulse_range(&self, level: u32) -> Option<String> {
        let lengths = || self.edges.pulses(level).map(CycleSpan::length_cycles);
        let shortest = Duration::from_cycles(lengths().min()? as f64);
        let longest = Duration::from_cycles(lengths().max()? as f64);
        Some(format!(
            "{}..{}",
            shortest.to_lower_bound(),
            longest.to_upper_bound()
        ))
    }
}
