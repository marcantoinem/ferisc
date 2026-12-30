//! Why a text does not assemble.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsmError {
    /// From 1.
    pub line: usize,
    pub message: String,
}

impl fmt::Display for AsmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for AsmError {}
