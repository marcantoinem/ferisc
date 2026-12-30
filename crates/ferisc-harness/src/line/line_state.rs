//! What the coder remembers of the line.

/// The line after some bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineState {
    pub level: bool,
    /// Length of the run that the stuffing rule counts, up to this level.
    pub run_count: usize,
}
