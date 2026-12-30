//! Bits with no edge of their own.

use super::line_bit::LineBit;
use crate::trace::{CycleSpan, LevelEdge};

/// How a reader takes a line in `nrz` or `nrzi`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClockedLine {
    /// `nrzi`: a bit is 0 when the line toggles at its start.
    pub is_nrzi: bool,
    pub bit_cycles: f64,
    pub word_bit_count: usize,
    /// The level before the first edge.
    pub first_level: u32,
    /// The bit that a line at rest reads as, all along.
    pub quiet_bit: u32,
    /// Bits that end later are not read.
    pub end_cycle: u64,
}

/// Reads the bits of a line in `nrz` or `nrzi`: one every bit time from the
/// first edge off the idle line, the clock set again by each edge. A frame
/// ends with a whole word of quiet line, which is dropped.
pub struct ClockedBitReader<'a> {
    edges: &'a [LevelEdge],
    line: ClockedLine,
}

/// Where a bit starts.
#[derive(Clone, Copy)]
struct Cursor {
    start_cycle: f64,
    /// The first edge that is not before the bit.
    edge: usize,
}

impl<'a> ClockedBitReader<'a> {
    pub fn new(edges: &'a [LevelEdge], line: ClockedLine) -> Self {
        ClockedBitReader { edges, line }
    }

    pub fn read(&self) -> Vec<Vec<LineBit>> {
        let mut frames = Vec::new();
        let mut first_edge = 0;
        while first_edge < self.edges.len() {
            let (bits, end) = self.read_frame(first_edge);
            frames.push(bits);
            let next_edge = self.skip_edges(end.edge, |cycle| cycle < end.start_cycle);
            first_edge = next_edge.max(first_edge + 1);
        }
        frames.retain(|bits| !bits.is_empty());
        frames
    }
}

impl ClockedBitReader<'_> {
    /// The frame that starts on an edge, and where its last bit ends.
    fn read_frame(&self, edge: usize) -> (Vec<LineBit>, Cursor) {
        let mut cursor = Cursor {
            start_cycle: self.edges[edge].cycle as f64,
            edge,
        };
        let mut bits = Vec::new();
        while let Some((bit, next)) = self.read_bit(cursor) {
            bits.push(bit);
            cursor = next;
            if self.ends_quiet(&bits) {
                bits.truncate(bits.len() - self.line.word_bit_count);
                break;
            }
        }
        (bits, cursor)
    }

    /// The bit at `cursor` and where the next one starts; `None` past the
    /// end.
    fn read_bit(&self, cursor: Cursor) -> Option<(LineBit, Cursor)> {
        let (start, half) = (cursor.start_cycle, self.line.bit_cycles / 2.0);
        let near = self.skip_edges(cursor.edge, |cycle| cycle < start - half);
        let past_middle = self.skip_edges(near, |cycle| cycle <= start + half);
        // The edge that ends this bit, when there is one, sets the clock.
        let latest = start + 1.5 * self.line.bit_cycles;
        let clock_edge = self.edge_cycle(past_middle).filter(|&cycle| cycle < latest);
        let end = clock_edge.unwrap_or(start + self.line.bit_cycles);
        let toggles = self
            .edge_cycle(near)
            .is_some_and(|cycle| cycle < start + half);
        let value = match self.line.is_nrzi {
            true => u32::from(!toggles),
            false => self.level_before(past_middle),
        };
        let bit = LineBit {
            span: CycleSpan::new(start as u64, end as u64),
            value,
        };
        let next = Cursor {
            start_cycle: end,
            edge: past_middle,
        };
        (end <= self.line.end_cycle as f64).then_some((bit, next))
    }

    /// The first edge from `edge` on that is not `skipped` by its cycle.
    fn skip_edges(&self, edge: usize, skipped: impl Fn(f64) -> bool) -> usize {
        edge + self.edges[edge..]
            .iter()
            .take_while(|edge| skipped(edge.cycle as f64))
            .count()
    }

    fn edge_cycle(&self, edge: usize) -> Option<f64> {
        self.edges.get(edge).map(|edge| edge.cycle as f64)
    }

    fn level_before(&self, edge: usize) -> u32 {
        match edge {
            0 => self.line.first_level,
            _ => self.edges[edge - 1].level,
        }
    }

    fn ends_quiet(&self, bits: &[LineBit]) -> bool {
        let last_word = bits
            .rchunks(self.line.word_bit_count)
            .next()
            .unwrap_or_default();
        bits.len().is_multiple_of(self.line.word_bit_count)
            && last_word.iter().all(|bit| bit.value == self.line.quiet_bit)
    }
}
