//! A spare copy of a program: two state machines run it in the same clock
//! cycles and drive the same pins, so either one can stop at any moment and
//! the pins do not show it (docs/spare-copy.md).
//!
//! It needs nothing from the chip but what it already does:
//! - one write to `CTRL` restarts and enables several state machines at
//!   once, which aligns their clock dividers too;
//! - two state machines that write the same value to a pin in the same cycle
//!   give that value, and a stopped one writes nothing;
//! - a FIFO link gives a word to two TX FIFOs in the same cycle.

use crate::harness::{FIFO_DEPTHS, Harness, SmSetup, reg};
use ferisc::Program;
use ferisc::config::Pins;
use ferisc::prelude::*;

/// Passes the host's words on to the state machines linked to it.
#[program]
pub fn relay() {
    loop {
        pull();
        isr = osr;
        push();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The copies did not come to wait for a word: they are in the middle of
    /// something, or the program never waits on its TX FIFO.
    Busy,
    /// The two copies returned different words.
    Mismatch { main: u32, spare: u32 },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Busy => write!(f, "the program is not waiting for a word"),
            Error::Mismatch { main, spare } => {
                write!(f, "the copies returned {main:#x} and {spare:#x}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Two state machines that run the same program in step.
#[derive(Debug, Clone)]
pub struct Pair {
    main: u8,
    spare: u8,
    feeder: Option<u8>,
    /// Copies that still count, one bit per state machine.
    alive: u8,
    /// `SHIFTCTRL` of each state machine, without the FIFO link.
    shiftctrl: [u32; 4],
}

impl Pair {
    /// The host writes each word to both copies: enough for messages that
    /// fit the TX FIFO.
    pub fn new(main: u8, spare: u8) -> Self {
        assert!(main < 4 && spare < 4 && main != spare, "two different state machines");
        Pair { main, spare, feeder: None, alive: 1 << main | 1 << spare, shiftctrl: [0; 4] }
    }

    /// The host writes each word once, to state machine `feeder`, which hands
    /// it to both copies: for messages longer than the TX FIFO, and programs
    /// that look at the TX FIFO without waiting on it.
    pub fn fed_by(mut self, feeder: u8) -> Self {
        assert!(feeder < 4 && feeder != self.main && feeder != self.spare, "a third state machine");
        self.feeder = Some(feeder);
        self
    }

    fn both(&self) -> u8 {
        1 << self.main | 1 << self.spare
    }

    fn alive_sms(&self) -> impl Iterator<Item = u8> + use<> {
        let alive = self.alive;
        (0..4).filter(move |sm| alive >> sm & 1 == 1)
    }

    /// One write to `CTRL`, the other state machines left as they are.
    fn control(&self, h: &mut Harness<'_>, restart: u8, enable: u8) {
        let others = h.read(reg::CTRL) as u8 & 15 & !self.both();
        h.restart(restart, others | enable);
    }

    /// Loads `program` in state machine `sm`, which must be stopped.
    fn load_one(&mut self, h: &mut Harness<'_>, sm: u8, program: &Program, clkdiv: u32, pins: Pins) {
        assert_eq!(program.origin, 0, "a copy starts at address 0");
        assert!(program.config.shift.tx_link.is_none(), "the TX FIFO of a copy is already linked");
        h.load_into(1 << sm, program);
        h.configure(sm, program, SmSetup { clkdiv: 0, pins });
        h.write(reg::clkdiv(sm), clkdiv);
        self.shiftctrl[usize::from(sm)] = program.registers(0, pins).shiftctrl;
    }

    fn link(&self, h: &mut Harness<'_>, sm: u8, on: bool) {
        if let Some(feeder) = self.feeder {
            let link = if on { 1 << 4 | u32::from(feeder) << 5 } else { 0 };
            h.write(reg::shiftctrl(sm), self.shiftctrl[usize::from(sm)] | link);
        }
    }

    /// Loads `program` in both copies, stopped and in step. `clkdiv` is the
    /// value of the register, `idle` instructions to run once for the idle
    /// level of the pins. Words may be queued before [`start`](Self::start).
    pub fn load(&mut self, h: &mut Harness<'_>, program: &Program, clkdiv: u32, pins: Pins, idle: &[u16]) {
        self.control(h, self.both(), 0);
        self.alive = self.both();
        for sm in [self.main, self.spare] {
            self.load_one(h, sm, program, 0, pins);
            for &instruction in idle {
                h.exec(sm, instruction);
            }
            h.write(reg::clkdiv(sm), clkdiv);
            self.link(h, sm, true);
        }
        if let Some(feeder) = self.feeder {
            let others = h.read(reg::CTRL) as u8 & 15 & !(1 << feeder);
            h.restart(1 << feeder, others);
            h.load_into(1 << feeder, &relay());
            h.configure(feeder, &relay(), SmSetup::default());
            h.enable(others | 1 << feeder);
        }
        // Same PC, same registers, same phase of the clock divider.
        self.control(h, self.both(), 0);
    }

    /// Starts both copies in the same clock cycle.
    pub fn start(&self, h: &mut Harness<'_>) {
        self.control(h, 0, self.alive);
    }

    /// Waits until the running copies wait for a word.
    pub fn wait_idle(&self, h: &mut Harness<'_>) -> Result<(), Error> {
        let stalled = u32::from(self.alive) << 24;
        for _ in 0..1000 {
            h.write(reg::FDEBUG, stalled);
            h.ticks(200);
            // With a feeder, its FIFOs must be empty as well.
            let queued = self.feeder.is_some_and(|sm| {
                let empty = 1 << (24 + sm) | 1 << (8 + sm);
                h.read(reg::FSTAT) & empty != empty
            });
            if !queued && h.read(reg::FDEBUG) & stalled == stalled {
                return Ok(());
            }
        }
        Err(Error::Busy)
    }

    /// Queues words for the program.
    ///
    /// Without a feeder, the two TX FIFOs are written one after the other, so
    /// the copies must not run in between: each burst of 8 words waits until
    /// they wait for a word, and stops them for the time of the writes.
    pub fn put(&self, h: &mut Harness<'_>, words: &[u32]) -> Result<(), Error> {
        if let Some(feeder) = self.feeder {
            for &word in words {
                while h.read(reg::FSTAT) >> (16 + feeder) & 1 == 1 {
                    h.ticks(16);
                }
                h.write(reg::txf(feeder), word);
            }
            return Ok(());
        }
        let running = h.read(reg::CTRL) as u8 & self.alive != 0;
        for burst in words.chunks(FIFO_DEPTHS[0] as usize) {
            if running {
                self.wait_idle(h)?;
                self.control(h, 0, 0);
            }
            for sm in self.alive_sms() {
                h.write_burst(reg::txf(sm), burst);
            }
            if running {
                self.control(h, 0, self.alive);
            }
        }
        Ok(())
    }

    /// Reads `count` words, at most the 8 of the RX FIFO, that both copies
    /// already hold, and compares them.
    pub fn get(&self, h: &mut Harness<'_>, count: usize) -> Result<Vec<u32>, Error> {
        let mut copies = self.alive_sms().map(|sm| h.read_burst(reg::rxf(sm), count));
        let first = copies.next().expect("a copy that runs");
        if let Some(second) = copies.next()
            && let Some((&a, &b)) = first.iter().zip(&second).find(|(a, b)| a != b)
        {
            let (main, spare) = if self.main < self.spare { (a, b) } else { (b, a) };
            return Err(Error::Mismatch { main, spare });
        }
        Ok(first)
    }

    /// Whether the FIFO flags of the copies agree, from one read of `FSTAT`.
    /// Copies in step always agree once the host has served both, so a copy
    /// that hangs shows here as soon as its FIFOs fill or do not drain.
    pub fn in_step(&self, h: &mut Harness<'_>) -> bool {
        let fstat = h.read(reg::FSTAT) & 0x0101_0101 * 15;
        let flags = |sm: u8| fstat >> sm & 0x0101_0101;
        self.alive != self.both() || flags(self.main) == flags(self.spare)
    }

    /// Stops one copy, at any moment. The other goes on alone.
    pub fn retire(&mut self, h: &mut Harness<'_>, sm: u8) {
        assert!(self.both() >> sm & 1 == 1, "SM{sm} is not a copy");
        assert!(self.alive != 1 << sm, "SM{sm} is the last copy");
        self.alive &= !(1 << sm);
        self.control(h, 0, self.alive);
        // Its TX FIFO, once full, would keep the feeder's words from the
        // copy that runs.
        self.link(h, sm, false);
    }

    fn retired(&self) -> u8 {
        assert_ne!(self.alive, self.both(), "no copy is retired");
        if self.alive >> self.main & 1 == 1 { self.spare } else { self.main }
    }

    /// Loads the retired copy again, with the program the other one runs,
    /// and puts it back in step the next time that one waits for a word.
    pub fn rejoin(&mut self, h: &mut Harness<'_>, program: &Program, clkdiv: u32, pins: Pins) -> Result<(), Error> {
        let back = self.retired();
        self.load_one(h, back, program, clkdiv, pins);
        self.wait_idle(h)?;
        self.link(h, back, true);
        self.alive = self.both();
        self.control(h, self.both(), self.both());
        Ok(())
    }

    /// Changes the program without a pause: loads `program` in the retired
    /// copy while the other one runs, and lets it take over the next time
    /// that one waits for a word. The old program's state machine is then
    /// the retired one ([`rejoin`](Self::rejoin) it with the new program).
    pub fn replace(&mut self, h: &mut Harness<'_>, program: &Program, clkdiv: u32, pins: Pins) -> Result<(), Error> {
        let next = self.retired();
        self.load_one(h, next, program, clkdiv, pins);
        self.wait_idle(h)?;
        let old = if next == self.main { self.spare } else { self.main };
        self.link(h, next, true);
        self.alive = 1 << next;
        self.control(h, self.alive, self.alive);
        self.link(h, old, false);
        Ok(())
    }
}
