//! What can go wrong between two copies.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpareError {
    /// The copies did not come to wait for a word: they are in the middle of
    /// something, or the program never waits on its TX FIFO.
    Busy,
    /// The two copies returned different words.
    Mismatch { main: u32, spare: u32 },
}

impl fmt::Display for SpareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpareError::Busy => write!(f, "the program is not waiting for a word"),
            SpareError::Mismatch { main, spare } => {
                write!(f, "the copies returned {main:#x} and {spare:#x}")
            }
        }
    }
}

impl std::error::Error for SpareError {}
