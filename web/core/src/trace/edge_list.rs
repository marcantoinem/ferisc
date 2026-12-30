//! The edges and the pulses of a row.

use super::cycle_span::CycleSpan;
use super::level_reader::LevelReader;
use super::row::Row;

/// A change of level: `level` holds from `cycle` on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelEdge {
    pub cycle: u64,
    pub level: u32,
}

/// The edges of one row over a span, in time order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EdgeList {
    /// Arrival Usage: from the first edge on. Position Usage: each edge with
    /// its neighbours.
    edges: Vec<LevelEdge>,
}

impl EdgeList {
    /// The edges at the cycles of `span`; one at its first cycle is against
    /// the level of the cycle before.
    pub fn from_levels(levels: &impl LevelReader, row: Row, span: CycleSpan) -> Self {
        let mut previous = levels.read_level(row, span.begin_cycle.saturating_sub(1));
        let edge_at = |cycle| {
            let level = levels.read_level(row, cycle);
            let changed = std::mem::replace(&mut previous, level) != level;
            changed.then_some(LevelEdge { cycle, level })
        };
        EdgeList {
            edges: span.cycles().filter_map(edge_at).collect(),
        }
    }

    pub fn as_slice(&self) -> &[LevelEdge] {
        &self.edges
    }

    /// The whole pulses at `level`: those with both their edges in the span.
    pub fn pulses(&self, level: u32) -> impl Iterator<Item = CycleSpan> + '_ {
        let of_level = move |pair: &&[LevelEdge]| pair[0].level == level;
        let pairs = self.edges.windows(2).filter(of_level);
        pairs.map(|pair| CycleSpan::new(pair[0].cycle, pair[1].cycle))
    }
}

#[cfg(test)]
mod tests {
    use super::super::run_level_reader::RunLevelReader;
    use super::*;

    /// Low 3 cycles, high 2, low 4, high from then on.
    fn edges(begin_cycle: u64, end_cycle: u64) -> EdgeList {
        let levels = RunLevelReader::new(&[(8, &[(0, 3), (1, 2), (0, 4), (1, 1)])]);
        EdgeList::from_levels(
            &levels,
            Row::from_id(8),
            CycleSpan::new(begin_cycle, end_cycle),
        )
    }

    #[test]
    fn an_edge_at_the_first_cycle_counts() {
        let first = LevelEdge { cycle: 3, level: 1 };
        assert_eq!(edges(3, 5).as_slice(), [first]);
    }

    #[test]
    fn a_pulse_cut_by_the_end_is_not_one() {
        assert_eq!(
            edges(0, 20).pulses(1).collect::<Vec<_>>(),
            [CycleSpan::new(3, 5)]
        );
        assert_eq!(edges(0, 9).pulses(0).count(), 0);
    }
}
