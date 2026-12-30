//! A stretch of the run.

/// The cycles from `begin_cycle` to before `end_cycle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CycleSpan {
    pub begin_cycle: u64,
    pub end_cycle: u64,
}

impl CycleSpan {
    pub fn new(begin_cycle: u64, end_cycle: u64) -> Self {
        CycleSpan {
            begin_cycle,
            end_cycle,
        }
    }

    pub fn length_cycles(self) -> u64 {
        self.end_cycle - self.begin_cycle
    }

    /// The span but its first cycle: where the levels can differ from the
    /// cycle before in the span.
    pub fn after_first(self) -> Self {
        CycleSpan {
            begin_cycle: self.begin_cycle + 1,
            end_cycle: self.end_cycle,
        }
    }

    pub fn cycles(self) -> std::ops::Range<u64> {
        self.begin_cycle..self.end_cycle
    }
}
