//! Two state machines that run the same program in step.

use super::SpareError;
use super::copies::Copies;
use super::feeder::Feeder;
use crate::{Chip, Harness, Reg, SmSetup};
use ferisc::Program;
use ferisc::config::Pins;

/// A program on two state machines, one of them a spare.
///
/// `clkdiv` arguments are values of the `CLKDIV` register.
///
/// # Assumptions
///
/// - Every call gets the harness of the same chip.
/// - Programs start at address 0 and leave their TX FIFO unlinked.
///
/// # Guarantees
///
/// - The state machines outside the pair and its feeder keep running, and
///   see nothing.
/// - Copies in step run each instruction in the same clock cycle.
#[derive(Debug, Clone)]
pub struct Pair {
    copies: Copies,
    feeder: Option<Feeder>,
    /// `SHIFTCTRL` of each state machine, without the FIFO link. Position
    /// Usage.
    shiftctrl: [u32; 4],
}

impl Pair {
    /// Polls of [`wait_idle`](Self::wait_idle) before it gives up.
    const IDLE_POLL_COUNT: usize = 1000;

    /// Time between two polls.
    const IDLE_POLL_TICKS: usize = 200;

    /// The host writes each word to both copies: enough for messages that
    /// fit the TX FIFO.
    ///
    /// # Panics
    ///
    /// When `main` and `spare` are not two different state machines.
    pub fn new(main: u8, spare: u8) -> Self {
        Pair {
            copies: Copies::new(main, spare),
            feeder: None,
            shiftctrl: [0; 4],
        }
    }

    /// The host writes each word once, to state machine `feeder`, which hands
    /// it to both copies: for messages longer than the TX FIFO, and programs
    /// that look at the TX FIFO without waiting on it.
    ///
    /// # Panics
    ///
    /// When `feeder` is not a third state machine.
    pub fn fed_by(self, feeder: u8) -> Self {
        let copy = feeder == self.copies.main || feeder == self.copies.spare;
        assert!(!copy, "a third state machine");
        Pair {
            feeder: Some(Feeder::new(feeder)),
            ..self
        }
    }

    /// Loads `program` in both copies, stopped and in step. `idle` holds
    /// instructions to run once for the idle level of the pins. Words may be
    /// queued before [`start`](Self::start).
    ///
    /// # Panics
    ///
    /// When `program` does not start at address 0 or links its TX FIFO.
    pub fn load(
        &mut self,
        h: &mut Harness<'_>,
        program: &Program,
        clkdiv: u32,
        pins: Pins,
        idle: &[u16],
    ) {
        self.control(h, self.copies.both(), 0);
        self.copies = self.copies.joined();
        for sm in [self.copies.main, self.copies.spare] {
            self.load_copy(h, sm, program, 0, pins);
            idle.iter().for_each(|&instruction| h.exec(sm, instruction));
            h.write(Reg::clkdiv(sm), clkdiv);
            self.set_link(h, sm, true);
        }
        if let Some(feeder) = self.feeder {
            feeder.start(h);
        }
        // Same PC, same registers, same phase of the clock divider.
        self.control(h, self.copies.both(), 0);
    }

    /// Starts both copies in the same clock cycle.
    pub fn start(&self, h: &mut Harness<'_>) {
        self.control(h, 0, self.copies.alive);
    }

    /// Waits until the running copies wait for a word.
    ///
    /// # Errors
    ///
    /// [`SpareError::Busy`] when they do not within 200,000 cycles or more.
    pub fn wait_idle(&self, h: &mut Harness<'_>) -> Result<(), SpareError> {
        match (0..Self::IDLE_POLL_COUNT).any(|_| self.poll_idle(h)) {
            true => Ok(()),
            false => Err(SpareError::Busy),
        }
    }

    /// Queues words for the program.
    ///
    /// Without a feeder, the two TX FIFOs are written one after the other, so
    /// the copies must not run in between: each burst of 8 words waits until
    /// they wait for a word, and stops them for the time of the writes.
    ///
    /// # Errors
    ///
    /// [`SpareError::Busy`] as [`wait_idle`](Self::wait_idle), without a
    /// feeder.
    pub fn put(&self, h: &mut Harness<'_>, words: &[u32]) -> Result<(), SpareError> {
        match self.feeder {
            Some(feeder) => {
                feeder.feed(h, words);
                Ok(())
            }
            None => self.put_twice(h, words),
        }
    }

    /// Reads `count` words that both copies already hold, and compares them.
    ///
    /// # Assumptions
    ///
    /// `count` is at most the 8 words of the RX FIFO.
    ///
    /// # Errors
    ///
    /// [`SpareError::Mismatch`] with the first words that differ.
    pub fn get(&self, h: &mut Harness<'_>, count: usize) -> Result<Vec<u32>, SpareError> {
        let mut read = self
            .copies
            .alive_sms()
            .map(|sm| h.read_burst(Reg::rxf(sm), count));
        let main = read.next().expect("a copy that runs");
        // A copy alone agrees with itself.
        let spare = read.next().unwrap_or_else(|| main.clone());
        match main.iter().zip(&spare).find(|(main, spare)| main != spare) {
            Some((&main, &spare)) => Err(SpareError::Mismatch { main, spare }),
            None => Ok(main),
        }
    }

    /// Whether the FIFO flags of the copies agree, from one read of `FSTAT`.
    /// Copies in step always agree once the host has served both, so a copy
    /// that hangs shows here as soon as its FIFOs fill or do not drain.
    pub fn in_step(&self, h: &mut Harness<'_>) -> bool {
        let fstat = h.read(Reg::FSTAT);
        self.copies != self.copies.joined() || self.copies.agree_in(fstat)
    }

    /// Stops copy `sm`, at any moment. The other goes on alone.
    ///
    /// # Panics
    ///
    /// When `sm` is not a copy, or the last one.
    pub fn retire(&mut self, h: &mut Harness<'_>, sm: u8) {
        self.copies = self.copies.without(sm);
        self.control(h, 0, self.copies.alive);
        // Its TX FIFO, once full, would keep the feeder's words from the
        // copy that runs.
        self.set_link(h, sm, false);
    }

    /// Loads the retired copy again, with the program the other one runs,
    /// and puts it back in step the next time that one waits for a word.
    ///
    /// # Errors
    ///
    /// [`SpareError::Busy`] as [`wait_idle`](Self::wait_idle).
    ///
    /// # Panics
    ///
    /// When no copy is retired, or as [`load`](Self::load).
    pub fn rejoin(
        &mut self,
        h: &mut Harness<'_>,
        program: &Program,
        clkdiv: u32,
        pins: Pins,
    ) -> Result<(), SpareError> {
        let back = self.copies.retired();
        self.load_copy(h, back, program, clkdiv, pins);
        self.wait_idle(h)?;
        self.set_link(h, back, true);
        self.copies = self.copies.joined();
        self.control(h, self.copies.alive, self.copies.alive);
        Ok(())
    }

    /// Changes the program without a pause: loads `program` in the retired
    /// copy while the other one runs, and lets it take over the next time
    /// that one waits for a word. The old program's state machine is then
    /// the retired one ([`rejoin`](Self::rejoin) it with the new program).
    ///
    /// # Errors
    ///
    /// [`SpareError::Busy`] as [`wait_idle`](Self::wait_idle).
    ///
    /// # Panics
    ///
    /// When no copy is retired, or as [`load`](Self::load).
    pub fn replace(
        &mut self,
        h: &mut Harness<'_>,
        program: &Program,
        clkdiv: u32,
        pins: Pins,
    ) -> Result<(), SpareError> {
        let next = self.copies.retired();
        self.load_copy(h, next, program, clkdiv, pins);
        self.wait_idle(h)?;
        self.set_link(h, next, true);
        self.copies = self.copies.alone(next);
        self.control(h, self.copies.alive, self.copies.alive);
        self.set_link(h, self.copies.retired(), false);
        Ok(())
    }
}

impl Pair {
    /// One write to `CTRL`, the other state machines left as they are.
    fn control(&self, h: &mut Harness<'_>, restart: u8, enable: u8) {
        let others = h.read(Reg::CTRL) as u8 & 15 & !self.copies.both();
        h.restart(restart, others | enable);
    }

    /// Loads `program` in state machine `sm`, which must be stopped.
    fn load_copy(
        &mut self,
        h: &mut Harness<'_>,
        sm: u8,
        program: &Program,
        clkdiv: u32,
        pins: Pins,
    ) {
        assert_eq!(program.origin, 0, "a copy starts at address 0");
        let unlinked = program.config.shift.tx_link.is_none();
        assert!(unlinked, "the TX FIFO of a copy is already linked");
        h.load_into(1 << sm, program);
        h.configure(sm, program, SmSetup { clkdiv: 0, pins });
        h.write(Reg::clkdiv(sm), clkdiv);
        self.shiftctrl[usize::from(sm)] = program.registers(0, pins).shiftctrl;
    }

    /// Links the TX FIFO of `sm` to the feeder, if there is one, or not.
    fn set_link(&self, h: &mut Harness<'_>, sm: u8, on: bool) {
        let Some(feeder) = self.feeder else {
            return;
        };
        let link = feeder.link() * u32::from(on);
        h.write(Reg::shiftctrl(sm), self.shiftctrl[usize::from(sm)] | link);
    }

    /// Lets some time go by and looks whether the copies waited for a word
    /// in it, with none on its way.
    fn poll_idle(&self, h: &mut Harness<'_>) -> bool {
        let stalled = u32::from(self.copies.alive) << 24;
        h.write(Reg::FDEBUG, stalled);
        h.ticks(Self::IDLE_POLL_TICKS);
        self.feeder.is_none_or(|feeder| feeder.is_drained(h))
            && h.read(Reg::FDEBUG) & stalled == stalled
    }

    /// Writes `words` in the TX FIFO of each copy.
    fn put_twice(&self, h: &mut Harness<'_>, words: &[u32]) -> Result<(), SpareError> {
        let running = h.read(Reg::CTRL) as u8 & self.copies.alive;
        for burst in words.chunks(Chip::FIFO_WORD_COUNTS[0] as usize) {
            if running != 0 {
                self.pause(h)?;
            }
            for sm in self.copies.alive_sms() {
                h.write_burst(Reg::txf(sm), burst);
            }
            self.resume(h, running);
        }
        Ok(())
    }

    /// Stops the copies once they wait for a word.
    fn pause(&self, h: &mut Harness<'_>) -> Result<(), SpareError> {
        self.wait_idle(h)?;
        self.control(h, 0, 0);
        Ok(())
    }

    /// Starts the copies again if some were `running`.
    fn resume(&self, h: &mut Harness<'_>, running: u8) {
        if running != 0 {
            self.start(h);
        }
    }
}
