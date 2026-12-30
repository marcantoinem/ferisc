//! Levels written by hand, for the tests.

use super::level_reader::LevelReader;
use super::row::Row;
use std::collections::HashMap;

/// Reads the levels in rows given as runs of (level, cycles) from cycle 0;
/// the last level of a row holds after its runs.
pub struct RunLevelReader {
    /// Keyed Usage: the level of each cycle of a row.
    rows: HashMap<Row, Vec<u32>>,
}

impl RunLevelReader {
    pub fn new(rows: &[(i64, &[(u32, u64)])]) -> Self {
        let levels = |runs: &[(u32, u64)]| {
            runs.iter()
                .flat_map(|&(level, n)| std::iter::repeat_n(level, n as usize))
                .collect()
        };
        RunLevelReader {
            rows: rows
                .iter()
                .map(|&(row, runs)| (Row::from_id(row), levels(runs)))
                .collect(),
        }
    }

    /// The cycles of the longest row.
    pub fn length_cycles(&self) -> u64 {
        self.rows
            .values()
            .map(|levels| levels.len() as u64)
            .max()
            .unwrap_or(0)
    }
}

impl LevelReader for RunLevelReader {
    fn read_level(&self, row: Row, cycle: u64) -> u32 {
        let Some(levels) = self.rows.get(&row) else {
            return 0;
        };
        levels
            .get(cycle as usize)
            .or(levels.last())
            .copied()
            .unwrap_or(0)
    }
}
