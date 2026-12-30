//! The state machine that feeds both copies.

use crate::{Harness, Reg, SmSetup};
use ferisc::Program;
use ferisc::prelude::*;

/// Passes the host's words on to the state machines linked to it.
#[program]
fn relay() {
    loop {
        pull();
        isr = osr;
        push();
    }
}

/// Feeds each word it gets to both copies, through a FIFO link.
#[derive(Debug, Clone, Copy)]
pub struct Feeder {
    sm: u8,
}

impl Feeder {
    pub fn new(sm: u8) -> Self {
        assert!(sm < 4, "a third state machine");
        Feeder { sm }
    }

    /// The bits of `SHIFTCTRL` that link a TX FIFO to this feeder.
    pub fn link(self) -> u32 {
        1 << 4 | u32::from(self.sm) << 5
    }

    /// Loads and starts the relay, the other state machines left as they
    /// are.
    pub fn start(self, h: &mut Harness<'_>) {
        let relay: Program = relay();
        let sm = 1 << self.sm;
        let others = h.read(Reg::CTRL) as u8 & 15 & !sm;
        h.restart(sm, others);
        h.load_into(sm, &relay);
        h.configure(self.sm, &relay, SmSetup::default());
        h.enable(others | sm);
    }

    /// Waits for room and queues each word.
    pub fn feed(self, h: &mut Harness<'_>, words: &[u32]) {
        for &word in words {
            while h.read(Reg::FSTAT) >> (16 + self.sm) & 1 == 1 {
                h.ticks(16);
            }
            h.write(Reg::txf(self.sm), word);
        }
    }

    /// Both its FIFOs are empty: no word is on its way to the copies.
    pub fn is_drained(self, h: &mut Harness<'_>) -> bool {
        let empty = 1 << (24 + self.sm) | 1 << (8 + self.sm);
        h.read(Reg::FSTAT) & empty == empty
    }
}
