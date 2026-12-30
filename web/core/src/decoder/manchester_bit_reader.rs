//! Bits in Manchester code.

use super::line_bit::LineBit;
use crate::trace::{CycleSpan, LevelEdge};

/// Reads the bits of a line in Manchester code. A frame is a burst of edges
/// at most a bit time apart: it ends where the edge of a bit is missing.
pub struct ManchesterBitReader<'a> {
    edges: &'a [LevelEdge],
    bit_cycles: f64,
    /// The level after the middle of a 0.
    zero_level: u32,
}

impl<'a> ManchesterBitReader<'a> {
    pub fn new(edges: &'a [LevelEdge], bit_cycles: f64, zero_level: u32) -> Self {
        ManchesterBitReader {
            edges,
            bit_cycles,
            zero_level,
        }
    }

    pub fn read(&self) -> Vec<Vec<LineBit>> {
        let bursts = self
            .edges
            .chunk_by(|a, b| gap_cycles(a, b) < 1.5 * self.bit_cycles);
        bursts
            .filter(|burst| burst.len() > 1)
            .map(|burst| self.read_burst(burst))
            .collect()
    }
}

impl ManchesterBitReader<'_> {
    fn read_burst(&self, burst: &[LevelEdge]) -> Vec<LineBit> {
        let first = self.first_middle(burst);
        let middles = std::iter::successors(Some(first), |&index| self.next_middle(burst, index));
        middles.map(|index| self.bit_around(burst[index])).collect()
    }

    /// The first two edges a whole bit apart are both in the middle of a
    /// bit, which tells which of the edges before them are: an odd count of
    /// half bits means the burst starts on the edge between two bits.
    fn first_middle(&self, burst: &[LevelEdge]) -> usize {
        let half_cycles = 0.75 * self.bit_cycles;
        let is_whole = |pair: &[LevelEdge]| gap_cycles(&pair[0], &pair[1]) >= half_cycles;
        match burst.windows(2).position(is_whole) {
            Some(half_count) => half_count & 1,
            None => 0,
        }
    }

    fn next_middle(&self, burst: &[LevelEdge], index: usize) -> Option<usize> {
        let gap_to = |next: &LevelEdge| gap_cycles(&burst[index], next);
        if burst
            .get(index + 1)
            .is_some_and(|next| gap_to(next) > 0.75 * self.bit_cycles)
        {
            return Some(index + 1);
        }
        burst
            .get(index + 2)
            .filter(|next| gap_to(next) < 1.25 * self.bit_cycles)
            .map(|_| index + 2)
    }

    fn bit_around(&self, middle: LevelEdge) -> LineBit {
        let (cycle, half_cycles) = (middle.cycle as f64, self.bit_cycles / 2.0);
        LineBit {
            span: CycleSpan::new(
                (cycle - half_cycles).max(0.0) as u64,
                (cycle + half_cycles) as u64,
            ),
            value: middle.level ^ self.zero_level,
        }
    }
}

fn gap_cycles(from: &LevelEdge, to: &LevelEdge) -> f64 {
    (to.cycle - from.cycle) as f64
}
