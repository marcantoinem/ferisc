//! The levels of the chip's trace.

use super::cycle_span::CycleSpan;
use super::level_reader::LevelReader;
use super::row::Row;
use crate::chip::ChipDriver;

/// Reads the levels in a copy of the chip's trace, clipped to what the
/// trace still holds; a cycle outside it reads 0.
pub struct TraceLevelReader {
    begin_cycle: u64,
    /// Position Usage: the first trace word of each cycle from
    /// `begin_cycle` on.
    pins: Vec<u32>,
}

impl TraceLevelReader {
    pub fn new(chip: &impl ChipDriver, span: CycleSpan) -> Self {
        let state = chip.state();
        let held_cycles = u64::from(state.trace_capacity_cycles);
        let first_cycle = state.trace_written_cycles.saturating_sub(held_cycles);
        let begin_cycle = span.begin_cycle.max(first_cycle);
        let end_cycle = span.end_cycle.min(state.trace_written_cycles);
        let pins = match begin_cycle < end_cycle {
            true => chip.trace_pins(begin_cycle, end_cycle),
            false => Vec::new(),
        };
        TraceLevelReader { begin_cycle, pins }
    }
}

impl LevelReader for TraceLevelReader {
    fn read_level(&self, row: Row, cycle: u64) -> u32 {
        let index = cycle.checked_sub(self.begin_cycle);
        let word = index
            .and_then(|index| self.pins.get(index as usize))
            .copied()
            .unwrap_or(0);
        row.to_trace_bit().map_or(0, |bit| word >> bit & 1)
    }
}
