//! One run of a level.

/// A level that holds for `length_cycles` cycles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelRun {
    pub level: u32,
    pub length_cycles: u64,
}
