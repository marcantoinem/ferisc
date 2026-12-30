//! A rule on a run.

use super::duration::Duration;
use super::edge::Edge;
use super::quantity::QuantityKind;
use super::rule::{Measure, Rule, Selection};
use super::verdict::Verdict;
use crate::trace::{CycleSpan, EdgeList, LevelReader};

/// Evaluates rules on the levels of a run.
pub struct RuleEvaluator<'a, L: LevelReader> {
    levels: &'a L,
    run: CycleSpan,
}

impl<'a, L: LevelReader> RuleEvaluator<'a, L> {
    pub fn new(levels: &'a L, run: CycleSpan) -> Self {
        RuleEvaluator { levels, run }
    }

    pub fn evaluate(&self, rule: &Rule) -> Verdict {
        match rule.measure {
            Measure::Count(edge) => count_verdict(rule, self.edge_cycles(edge).len()),
            Measure::Between(from, to) => {
                self.interval_verdict(rule, &selected(self.intervals(from, to), rule.selection))
            }
        }
    }
}

impl<L: LevelReader> RuleEvaluator<'_, L> {
    fn edge_cycles(&self, edge: Edge) -> Vec<u64> {
        let edges = EdgeList::from_levels(self.levels, edge.row, self.run);
        let wanted = edges
            .as_slice()
            .iter()
            .filter(|&&found| edge.kind.is_kind_of(found));
        wanted.map(|found| found.cycle).collect()
    }

    /// From each edge `from` to the first edge `to` after it.
    fn intervals(&self, from: Edge, to: Edge) -> Vec<CycleSpan> {
        let ends = self.edge_cycles(to);
        let interval = |begin: u64| {
            let end = ends.get(ends.partition_point(|&end| end <= begin))?;
            Some(CycleSpan::new(begin, *end))
        };
        self.edge_cycles(from)
            .into_iter()
            .filter_map(interval)
            .collect()
    }

    fn interval_verdict(&self, rule: &Rule, intervals: &[CycleSpan]) -> Verdict {
        let is_out = |interval: &&CycleSpan| !rule.limit.holds(interval.length_cycles() as f64);
        let Some(range) = range_text(intervals) else {
            let text = format!("{}never seen in the run", rule.to_prefix());
            return Verdict {
                is_kept: false,
                text,
                miss: None,
            };
        };
        let Some(&miss) = intervals.iter().find(is_out) else {
            let text = format!("{}{range}{}", rule.to_prefix(), over(rule, intervals.len()));
            return Verdict {
                is_kept: true,
                text,
                miss: None,
            };
        };
        let out_of = match rule.selection {
            Selection::Each => {
                format!(
                    " ({} of {} out)",
                    intervals.iter().filter(is_out).count(),
                    intervals.len()
                )
            }
            Selection::Longest | Selection::Shortest => String::new(),
        };
        let text = format!(
            "{}{} at {} after the start, needs {}{out_of}",
            rule.to_prefix(),
            to_duration(miss.length_cycles()),
            to_duration(miss.begin_cycle - self.run.begin_cycle),
            rule.limit.to_text(QuantityKind::Time)
        );
        Verdict {
            is_kept: false,
            text,
            miss: Some(miss),
        }
    }
}

fn count_verdict(rule: &Rule, edge_count: usize) -> Verdict {
    let is_kept = rule.limit.holds(edge_count as f64);
    let needs = match is_kept {
        true => String::new(),
        false => format!(", needs {}", rule.limit.to_text(QuantityKind::Count)),
    };
    let text = format!("{}{edge_count} edges{needs}", rule.to_prefix());
    Verdict {
        is_kept,
        text,
        miss: None,
    }
}

/// Those that the rule is about; the first of two as long as each other.
fn selected(intervals: Vec<CycleSpan>, selection: Selection) -> Vec<CycleSpan> {
    let length = |interval: &CycleSpan| interval.length_cycles();
    match selection {
        Selection::Each => intervals,
        Selection::Longest => intervals
            .into_iter()
            .rev()
            .max_by_key(length)
            .into_iter()
            .collect(),
        Selection::Shortest => intervals
            .into_iter()
            .min_by_key(length)
            .into_iter()
            .collect(),
    }
}

/// How many occurrences there were, for a rule about each.
fn over(rule: &Rule, count: usize) -> String {
    match rule.selection {
        Selection::Each => format!(" over {count}"),
        Selection::Longest | Selection::Shortest => String::new(),
    }
}

/// The shortest and the longest; `None` when there is no interval.
fn range_text(intervals: &[CycleSpan]) -> Option<String> {
    let lengths = || intervals.iter().map(|interval| interval.length_cycles());
    let (shortest, longest) = (lengths().min()?, lengths().max()?);
    if shortest == longest {
        return Some(to_duration(shortest).to_string());
    }
    Some(to_duration(shortest).to_range_text(to_duration(longest)))
}

fn to_duration(cycles: u64) -> Duration {
    Duration::from_cycles(cycles as f64)
}
