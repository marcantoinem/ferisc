//! The timing of a program.

use super::walker::Walker;
use crate::program::Program;
use std::collections::BTreeSet;

/// What the walk through a program found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Timing {
    /// Steps from an event or a `wait` to the next event, on some path.
    pub intervals: BTreeSet<u32>,
    /// Steps from a `wait` to the next event.
    pub after_wait: BTreeSet<u32>,
    /// Some path loops with no event: an interval set by data (a delay
    /// loop on X or Y).
    pub data_dependent: bool,
    /// Some path jumps through `pc`.
    pub computed_jump: bool,
}

impl Timing {
    /// Walks every path of `program`.
    ///
    /// # Panics
    ///
    /// When a word of `program` is a reserved encoding.
    pub fn from_program(program: &Program) -> Timing {
        let paths = Walker::new(program).walk();
        Timing {
            intervals: paths.intervals.into_keys().collect(),
            after_wait: paths.after_wait.into_keys().collect(),
            data_dependent: paths.eventless_loop.is_some(),
            computed_jump: paths.computed_jump.is_some(),
        }
    }
}
