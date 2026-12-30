//! One rule.

use super::edge::Edge;
use super::limit::Limit;
use super::quantity::QuantityKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    /// The time from an edge to the first given edge after it.
    Between(Edge, Edge),
    /// How many edges there are in the run.
    Count(Edge),
}

/// Which occurrences a rule holds for (a DMX break is the longest low).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Each,
    Longest,
    Shortest,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    /// Empty when the person gave none.
    pub name: String,
    pub selection: Selection,
    pub measure: Measure,
    pub limit: Limit,
}

impl Measure {
    pub fn quantity_kind(self) -> QuantityKind {
        match self {
            Measure::Between(..) => QuantityKind::Time,
            Measure::Count(_) => QuantityKind::Count,
        }
    }
}

impl Rule {
    /// The start of what is said of the rule: its name, when it has one.
    pub fn to_prefix(&self) -> String {
        match self.name.as_str() {
            "" => String::new(),
            name => format!("{name}: "),
        }
    }
}
