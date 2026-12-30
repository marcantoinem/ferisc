//! What the chip shows.

/// The chip between two edges of its clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChipState {
    /// The level of MISO.
    pub miso: u32,
    /// The system clock is high.
    pub clock_high: bool,
    /// Cycles recorded in the trace since reset.
    pub trace_written_cycles: u64,
    /// Cycles the trace keeps, the last ones.
    pub trace_capacity_cycles: u32,
}
