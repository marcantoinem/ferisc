use super::row::Row;

/// Reads the level of a row at a cycle: 0 or 1.
pub trait LevelReader {
    fn read_level(&self, row: Row, cycle: u64) -> u32;
}
