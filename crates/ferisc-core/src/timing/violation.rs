//! How a program breaks its contract.

use std::fmt;

/// Why a program breaks its contract. Each carries a path through the code
/// (instruction addresses, from the event or `wait` that starts it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Violation {
    /// Two events `steps` apart, a count the contract does not allow.
    Interval { steps: u32, path: Vec<usize> },
    /// An event `steps` after a `wait` completes, not allowed.
    AfterWait { steps: u32, path: Vec<usize> },
    /// A loop without an event, in a contract with no data-set gaps.
    DataDependent { path: Vec<usize> },
    /// A jump through `pc`: the walk cannot know the timing.
    ComputedJump { at: usize },
}

impl Violation {
    pub fn path(&self) -> &[usize] {
        match self {
            Violation::Interval { path, .. }
            | Violation::AfterWait { path, .. }
            | Violation::DataDependent { path } => path,
            Violation::ComputedJump { at } => std::slice::from_ref(at),
        }
    }

    /// The violation with its path told by source statement: `sources`
    /// holds the statement of each instruction, by address (as
    /// `Builder::finish_with_sources` gives them).
    pub fn describe(&self, sources: &[&str]) -> String {
        let route = route(self.path(), sources);
        match self {
            Violation::Interval { steps, .. } => {
                format!("{steps} steps between events, which the contract does not allow, {route}")
            }
            Violation::AfterWait { steps, .. } => format!(
                "an event {steps} steps after a wait, which the contract does not allow, {route}"
            ),
            Violation::DataDependent { .. } => {
                format!("a loop with no event (a gap set by data) {route}")
            }
            Violation::ComputedJump { .. } => {
                format!("a jump through pc {route}: its timing cannot be checked")
            }
        }
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let addresses: Vec<String> = self.path().iter().map(usize::to_string).collect();
        let path = addresses.join(" -> ");
        match self {
            Violation::Interval { steps, .. } => {
                write!(
                    f,
                    "events {steps} steps apart, not in the contract (path {path})"
                )
            }
            Violation::AfterWait { steps, .. } => write!(
                f,
                "an event {steps} steps after a wait, not in the contract (path {path})"
            ),
            Violation::DataDependent { .. } => {
                write!(
                    f,
                    "a loop with no event, so a gap set by data (path {path})"
                )
            }
            Violation::ComputedJump { at } => {
                write!(f, "a jump through pc at {at}: timing unknown")
            }
        }
    }
}

/// A program refused by [`Contract::certify`](super::Contract::certify):
/// every way it breaks its contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub violations: Vec<Violation>,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "program refused:")?;
        self.violations
            .iter()
            .try_for_each(|violation| write!(f, "\n  - {violation}"))
    }
}

impl std::error::Error for Refusal {}

/// The two ends of `path`, by statement.
fn route(path: &[usize], sources: &[&str]) -> String {
    match path {
        [] => String::new(),
        [only] => format!("at {}", place(*only, sources)),
        [from, .., to] => format!("from {} to {}", place(*from, sources), place(*to, sources)),
    }
}

fn place(address: usize, sources: &[&str]) -> String {
    match sources.get(address) {
        Some(source) => format!("`{source}`"),
        None => format!("instruction {address}"),
    }
}
