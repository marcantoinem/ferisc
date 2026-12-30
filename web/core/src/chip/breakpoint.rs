//! Where a run stops.

use serde::Serialize;

/// A state machine reaching an address. In JSON, the pair of both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(into = "(u8, u8)")]
pub struct Breakpoint {
    pub state_machine: u8,
    pub address: u8,
}

impl From<Breakpoint> for (u8, u8) {
    fn from(breakpoint: Breakpoint) -> Self {
        (breakpoint.state_machine, breakpoint.address)
    }
}
