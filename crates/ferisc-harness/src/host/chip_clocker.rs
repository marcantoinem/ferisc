//! The system clock, and what runs around its rising edges.

use crate::Chip;
use marlin::spade::prelude::*;

/// External logic: called before every rising edge with the chip and the
/// number of the cycle, it sees the outputs and may drive the `ui_in` and
/// `uio_in` bits that the host bridge does not use.
pub type External<'a> = Box<dyn FnMut(&mut Chip<'a>, u64) + 'a>;

/// Sampling of the outputs: called after every rising edge.
pub type Monitor<'a> = Box<dyn FnMut(&Chip<'a>, u64) + 'a>;

/// Clocks a chip, with external logic and a monitor around it.
pub struct ChipClocker<'a> {
    chip: Chip<'a>,
    cycle: u64,
    external: Option<External<'a>>,
    monitor: Option<Monitor<'a>>,
}

impl<'a> ChipClocker<'a> {
    pub fn new(chip: Chip<'a>) -> Self {
        ChipClocker {
            chip,
            cycle: 0,
            external: None,
            monitor: None,
        }
    }

    pub fn chip(&self) -> &Chip<'a> {
        &self.chip
    }

    pub fn chip_mut(&mut self) -> &mut Chip<'a> {
        &mut self.chip
    }

    /// Rising edges so far.
    pub fn cycle(&self) -> u64 {
        self.cycle
    }

    pub fn replace_external(&mut self, external: Option<External<'a>>) -> Option<External<'a>> {
        std::mem::replace(&mut self.external, external)
    }

    pub fn replace_monitor(&mut self, monitor: Option<Monitor<'a>>) -> Option<Monitor<'a>> {
        std::mem::replace(&mut self.monitor, monitor)
    }

    /// Goes to the next edge of the system clock, rising or falling.
    pub fn clock_half(&mut self) {
        match self.chip.clk {
            0 => self.raise(),
            _ => self.lower(),
        }
    }

    /// Goes through `count` edges.
    pub fn clock_halves(&mut self, count: usize) {
        for _ in 0..count {
            self.clock_half();
        }
    }
}

impl ChipClocker<'_> {
    fn raise(&mut self) {
        if let Some(external) = self.external.as_mut() {
            external(&mut self.chip, self.cycle);
        }
        self.chip.clk = 1;
        self.chip.eval();
        self.cycle += 1;
        self.sample();
    }

    fn sample(&mut self) {
        if let Some(monitor) = self.monitor.as_mut() {
            monitor(&self.chip, self.cycle);
        }
    }

    fn lower(&mut self) {
        self.chip.clk = 0;
        self.chip.eval();
    }
}
