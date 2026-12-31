use super::walker::Walker;
use super::{Refusal, Violation};
use crate::program::Program;
use std::collections::{BTreeMap, BTreeSet};

/// The timing a protocol allows a program: the step counts that may separate
/// two events, or an event from the `wait` before it, and whether data (a delay
/// loop counted by X or Y) may set gaps.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contract {
    pub intervals: BTreeSet<u32>,
    pub after_wait: BTreeSet<u32>,
    pub data_dependent: bool,
    /// Accepts jumps through `pc` (jump tables) without walking their targets,
    /// whose timing is then up to the program's author.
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

    /// A contract from step counts of any integer type, as
    /// `#[program(timing(...))]` writes them. A count that does not fit is left
    /// out, as no interval has it.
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

    /// The contract that also accepts jumps through `pc`, their targets not
    /// walked.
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

    /// Checks every path through `program`: each interval between events, and
    /// after each `wait`, must be one the contract allows, a loop without
    /// events needs a contract with data-set gaps, and a jump through `pc`
    /// needs the waiver.
    ///
    /// `chip/formal/timing.sby` proves that the chip runs any program at exactly
    /// these step counts, except when it stalls at a `wait`, at the line
    /// coder's bit clock or at a FIFO, which sets the FDEBUG stall flag. An
    /// accepted program thus never moves a pin early or late while FDEBUG shows
    /// no stall.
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
