//! What a console command gives.

use super::console_line::ConsoleLine;
use crate::chip::Breakpoint;
use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ConsoleAnswer {
    pub lines: Vec<ConsoleLine>,
    /// The console empties.
    pub clear: bool,
    /// The breakpoint, when a `run` stopped on it.
    pub stopped: Option<Breakpoint>,
}

impl From<Vec<ConsoleLine>> for ConsoleAnswer {
    fn from(lines: Vec<ConsoleLine>) -> Self {
        ConsoleAnswer {
            lines,
            ..ConsoleAnswer::default()
        }
    }
}
