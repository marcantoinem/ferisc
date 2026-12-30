//! What a protocol allows.

use super::walker::Walker;
use super::{Refusal, Violation};
use crate::program::Program;
use std::collections::{BTreeMap, BTreeSet};

/// The timing a protocol allows a program: the step counts that may
/// separate two events (and an event from the `wait` before it), and
/// whether gaps set by data (a delay loop counted by X or Y, a busy time
/// the host chooses) are part of the protocol.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contract {
    pub intervals: BTreeSet<u32>,
    pub after_wait: BTreeSet<u32>,
    pub data_dependent: bool,
    /// Jumps through `pc` (jump tables) accepted without being walked: the
    /// timing of their targets is then the program author's word.
    pub computed_jump: bool,
}

impl Contract {
    /// A contract allowing the step counts `intervals` between events.
    pub fn new(intervals: &[u32]) -> Self {
        Contract {
            intervals: intervals.iter().copied().collect(),
            ..Contract::default()
        }
    }

    /// A contract from step counts of any integer type, as `#[program(timing(...))]`
    /// writes them; a count that does not fit is left out (no interval has it).
    pub fn from_steps<T: TryInto<u32>>(
        intervals: impl IntoIterator<Item = T>,
        after_wait: impl IntoIterator<Item = T>,
        data_dependent: bool,
        computed_jump: bool,
    ) -> Self {
        Contract {
            intervals: step_counts(intervals),
            after_wait: step_counts(after_wait),
            data_dependent,
            computed_jump,
        }
    }

    /// The contract that also allows `steps` from the completion of a `wait`
    /// to the next event.
    pub fn after_wait(self, steps: &[u32]) -> Self {
        Contract {
            after_wait: self.after_wait.iter().chain(steps).copied().collect(),
            ..self
        }
    }

    /// The contract that also accepts jumps through `pc` (a waiver: their
    /// targets are not walked).
    pub fn computed_jump(self) -> Self {
        Contract {
            computed_jump: true,
            ..self
        }
    }

    /// The contract that also allows gaps set by data (counted delay loops).
    pub fn data_dependent(self) -> Self {
        Contract {
            data_dependent: true,
            ..self
        }
    }

    /// Checks `program` against the contract on every path through its code:
    /// every interval between events (and after each `wait`) must be one the
    /// contract allows, a loop without events needs a contract with data-set
    /// gaps, and a jump through `pc` needs the waiver.
    ///
    /// `formal/timing.sby` proves that the chip runs any program at exactly
    /// the step counts this walk adds up (1 + delay a step), holding one back
    /// only at a `wait`, at the line coder's bit clock, or at a FIFO, which
    /// sets the FDEBUG stall flag. So a program this accepts never moves a pin
    /// early or late while FDEBUG shows no stall: this check is the loader's
    /// half of that guarantee, the host's FIFO service the other.
    ///
    /// # Errors
    ///
    /// [`Refusal`], with every violation.
    ///
    /// # Panics
    ///
    /// When a word of `program` is a reserved encoding.
    pub fn certify(&self, program: &Program) -> Result<(), Refusal> {
        let paths = Walker::new(program).walk();
        let intervals = forbidden(&paths.intervals, &self.intervals)
            .map(|(steps, path)| Violation::Interval { steps, path });
        let after_wait = forbidden(&paths.after_wait, &self.after_wait)
            .map(|(steps, path)| Violation::AfterWait { steps, path });
        let data_dependent = paths
            .eventless_loop
            .filter(|_| !self.data_dependent)
            .map(|path| Violation::DataDependent { path });
        let computed_jump = paths
            .computed_jump
            .filter(|_| !self.computed_jump)
            .map(|at| Violation::ComputedJump { at });
        let violations: Vec<Violation> = intervals
            .chain(after_wait)
            .chain(data_dependent)
            .chain(computed_jump)
            .collect();
        if violations.is_empty() {
            return Ok(());
        }
        Err(Refusal { violations })
    }
}

fn step_counts<T: TryInto<u32>>(steps: impl IntoIterator<Item = T>) -> BTreeSet<u32> {
    steps
        .into_iter()
        .filter_map(|steps| steps.try_into().ok())
        .collect()
}

/// The step counts found that are not allowed, with their paths.
fn forbidden(
    found: &BTreeMap<u32, Vec<usize>>,
    allowed: &BTreeSet<u32>,
) -> impl Iterator<Item = (u32, Vec<usize>)> {
    found
        .iter()
        .filter(|(steps, _)| !allowed.contains(steps))
        .map(|(&steps, path)| (steps, path.clone()))
}
