//! The host as the tests see it.

use super::imem_burst::ImemBurst;
use super::lane_width::LaneWidth;
use super::spi_driver::SpiDriver;
use super::{External, Monitor, Probe, Reg, SmSetup, SpiTiming};
use crate::Chip;
use ferisc::Program;
use ferisc::config::Pins;
use ferisc::timing::{Contract, Refusal};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::error::Error;
use std::rc::Rc;

/// A simulated chip on its board: the host that drives its SPI port, and
/// whatever a test connects to its other pads.
///
/// State machines are numbered 0 to 3; a `mask` has one bit for each.
///
/// # Assumptions
///
/// - State machine numbers are below 4.
/// - A register address is below 128.
///
/// # Guarantees
///
/// - Between two calls the system clock is low, unless a transaction is in
///   progress ([`spi_begin`](Self::spi_begin)).
/// - A write has taken effect in the chip when the call returns.
/// - Every call takes a number of clock cycles that depends only on its
///   arguments, the link mode and the [`SpiTiming`].
pub struct Harness<'a> {
    spi: SpiDriver<'a>,
    /// Last value written to `HOST_CFG`.
    host_cfg: u32,
}

impl<'a> Harness<'a> {
    /// `HOST_CFG[0]`: the command byte and the data words go on 4 lanes.
    const QUAD_BIT: u32 = 1;

    /// Broadcast to the four program memories, first page in view: the state
    /// after reset.
    const IMEM_PAGE_RESET: u32 = 0xF0;

    /// Takes `chip` through reset.
    pub fn new(chip: Chip<'a>) -> Self {
        Harness {
            spi: SpiDriver::new(chip),
            host_cfg: 0,
        }
    }

    /// A new chip, compiled if the RTL changed, taken through reset.
    ///
    /// # Errors
    ///
    /// When the RTL does not build.
    pub fn from_runtime(runtime: &'a SpadeRuntime) -> Result<Self, Box<dyn Error>> {
        let chip = runtime.create_model::<Chip>(&Chip::model_config())?;
        Ok(Self::new(chip))
    }

    pub fn chip(&self) -> &Chip<'a> {
        self.spi.clocker().chip()
    }

    /// The pads, to drive by hand those that the host does not use.
    pub fn chip_mut(&mut self) -> &mut Chip<'a> {
        self.spi.clocker_mut().chip_mut()
    }

    /// Clock cycles since the start, reset included.
    pub fn cycle(&self) -> u64 {
        self.spi.clocker().cycle()
    }

    /// `uio_out`: GPIO outputs 0 to 7.
    pub fn uio_out(&self) -> u8 {
        self.chip().uio_out
    }

    /// `uio_oe`: which of GPIOs 0 to 7 are driven.
    pub fn uio_oe(&self) -> u8 {
        self.chip().uio_oe
    }

    /// GPIO outputs 8 to 14.
    pub fn uo(&self) -> u8 {
        self.chip().uo_out & 0x7F
    }

    /// Connects external logic, called before every rising edge, in place of
    /// the one there was.
    pub fn set_external(&mut self, external: impl FnMut(&mut Chip<'a>, u64) + 'a) {
        self.replace_external(Some(Box::new(external)));
    }

    /// Connects other external logic, or none. Returns the one there was.
    pub fn replace_external(&mut self, external: Option<External<'a>>) -> Option<External<'a>> {
        self.spi.clocker_mut().replace_external(external)
    }

    /// Samples the outputs after every rising edge with `monitor`, in place
    /// of the one there was.
    pub fn set_monitor(&mut self, monitor: impl FnMut(&Chip<'a>, u64) + 'a) {
        self.replace_monitor(Some(Box::new(monitor)));
    }

    /// Changes or removes the monitor. Returns the one there was.
    pub fn replace_monitor(&mut self, monitor: Option<Monitor<'a>>) -> Option<Monitor<'a>> {
        self.spi.clocker_mut().replace_monitor(monitor)
    }

    /// Records a level after every rising edge from now on, in place of the
    /// monitor there was.
    pub fn record(&mut self, level: impl Fn(&Chip<'a>) -> bool + 'a) -> Rc<RefCell<Vec<bool>>> {
        let samples = Rc::new(RefCell::new(Vec::new()));
        let sink = samples.clone();
        self.set_monitor(move |chip, _| sink.borrow_mut().push(level(chip)));
        samples
    }

    /// Records `probes` after every rising edge from now on, the first one
    /// in bit 0 of each sample, next to the monitor there was.
    ///
    /// # Assumptions
    ///
    /// There are at most 16 probes.
    pub fn capture(&mut self, probes: Vec<Probe<'a>>) -> Rc<RefCell<Vec<u16>>> {
        let samples = Rc::new(RefCell::new(Vec::new()));
        let sink = samples.clone();
        let mut previous = self.replace_monitor(None);
        self.set_monitor(move |chip, cycle| {
            if let Some(monitor) = previous.as_mut() {
                monitor(chip, cycle);
            }
            let bits = probes.iter().rev();
            let sample = bits.fold(0, |word, probe| word << 1 | u16::from(probe.level(chip)));
            sink.borrow_mut().push(sample);
        });
        samples
    }

    /// Loops output GPIO 8 back to input GPIO 8.
    pub fn loop_back(&mut self) {
        self.set_external(|chip, _| chip.drive(0, chip.output(0)));
    }

    /// One system clock cycle.
    pub fn tick(&mut self) {
        self.ticks(1);
    }

    /// `count` system clock cycles.
    pub fn ticks(&mut self, count: usize) {
        self.spi.clocker_mut().clock_halves(2 * count);
    }

    pub fn spi_timing(&self) -> SpiTiming {
        self.spi.timing()
    }

    /// Speed and phase of SCK from the next transaction on.
    pub fn set_spi_timing(&mut self, timing: SpiTiming) {
        self.spi.set_timing(timing);
    }

    /// Switches the host link between single and quad mode.
    pub fn set_quad(&mut self, on: bool) {
        self.host_cfg = self.host_cfg & !Self::QUAD_BIT | u32::from(on);
        self.write(Reg::HOST_CFG, self.host_cfg);
        self.spi.set_width(LaneWidth::from_quad(on));
    }

    /// Starts a transaction by hand: CS low, the command byte and, for a
    /// read, the dummy periods.
    pub fn spi_begin(&mut self, write: bool, reg: impl Into<Reg>) {
        self.spi.drive_command(write, reg.into());
    }

    /// The first `count` SCK periods of a word. Returns what was read.
    pub fn spi_periods(&mut self, out: u32, count: usize) -> u32 {
        self.spi.drive_periods(out, count)
    }

    /// Ends the transaction.
    pub fn spi_end(&mut self) {
        self.spi.drive_end();
    }

    pub fn write(&mut self, reg: impl Into<Reg>, value: u32) {
        self.write_burst(reg, &[value]);
    }

    /// Writes `values` in one transaction.
    pub fn write_burst(&mut self, reg: impl Into<Reg>, values: &[u32]) {
        self.transaction(true, reg.into(), values);
    }

    pub fn read(&mut self, reg: impl Into<Reg>) -> u32 {
        self.read_burst(reg, 1)[0]
    }

    /// Reads `count` words in one transaction.
    pub fn read_burst(&mut self, reg: impl Into<Reg>, count: usize) -> Vec<u32> {
        self.transaction(false, reg.into(), &vec![0; count])
    }

    /// Queues `words` on TX FIFO `sm`, waiting while it is full. `idle` runs
    /// after each word and on every wait, to drain an RX FIFO for example.
    pub fn feed(&mut self, sm: u8, words: &[u32], mut idle: impl FnMut(&mut Self)) {
        for &word in words {
            while self.is_tx_full(sm) {
                self.ticks(20);
                idle(self);
            }
            self.write(Reg::txf(sm), word);
            idle(self);
        }
    }

    /// Queues one word on TX FIFO `sm`, waiting while it is full.
    pub fn queue(&mut self, sm: u8, word: u32) {
        while self.is_tx_full(sm) {
            self.ticks(200);
        }
        self.write(Reg::txf(sm), word);
    }

    /// Moves every word of RX FIFO `sm` into `into`.
    pub fn drain(&mut self, sm: u8, into: &mut Vec<u32>) {
        while !self.is_rx_empty(sm) {
            into.push(self.read(Reg::rxf(sm)));
        }
    }

    /// Reads a word of RX FIFO `sm`, waiting while it is empty.
    ///
    /// # Assumptions
    ///
    /// The state machine pushes a word within 50 million cycles.
    ///
    /// # Panics
    ///
    /// When no word comes.
    pub fn receive(&mut self, sm: u8) -> u32 {
        let mut polls = 0;
        while self.is_rx_empty(sm) {
            self.ticks(500);
            polls += 1;
            assert!(polls < 100_000, "nothing came from SM{sm}");
        }
        self.read(Reg::rxf(sm))
    }

    /// Reads `count` words of RX FIFO `sm`, one transaction each.
    pub fn read_words(&mut self, sm: u8, count: usize) -> Vec<u32> {
        (0..count).map(|_| self.read(Reg::rxf(sm))).collect()
    }

    /// Loads a program at its origin in every state machine's memory.
    pub fn load(&mut self, program: &Program) {
        self.load_into(0b1111, program);
    }

    /// Loads a program at its origin in the memories of the state machines
    /// in `mask`.
    pub fn load_into(&mut self, mask: u8, program: &Program) {
        for burst in ImemBurst::from_program(program) {
            self.write(Reg::IMEM_PAGE, u32::from(mask & 15) << 4 | burst.page);
            self.write_burst(burst.offset, &burst.words);
        }
        self.write(Reg::IMEM_PAGE, Self::IMEM_PAGE_RESET);
    }

    /// Loads `program` like [`load_into`](Self::load_into) if it keeps
    /// `contract` on every path.
    ///
    /// # Errors
    ///
    /// [`Refusal`] when a path breaks the contract; nothing is then written
    /// to the chip.
    pub fn load_certified(
        &mut self,
        mask: u8,
        program: &Program,
        contract: &Contract,
    ) -> Result<(), Refusal> {
        contract.certify(program)?;
        self.load_into(mask, program);
        Ok(())
    }

    /// Writes the control registers of state machine `sm` for `program`.
    pub fn configure(&mut self, sm: u8, program: &Program, setup: SmSetup) {
        let registers = program.registers(setup.clkdiv, setup.pins);
        self.write(Reg::clkdiv(sm), registers.clkdiv);
        self.write(Reg::execctrl(sm), registers.execctrl);
        self.write(Reg::shiftctrl(sm), registers.shiftctrl);
        self.write(Reg::pinctrl(sm), registers.pinctrl);
        self.write(Reg::codectrl(sm), registers.codectrl);
        self.write(Reg::crcpoly(sm), registers.crcpoly);
    }

    /// Like [`configure`](Self::configure), with the clock divider for one
    /// step at `step_hz` (fraction included) at [`Chip::CLOCK_HZ`].
    pub fn configure_at(&mut self, sm: u8, program: &Program, step_hz: u64, pins: Pins) {
        self.configure(sm, program, SmSetup { clkdiv: 0, pins });
        let registers = program.registers_at(Chip::CLOCK_HZ, step_hz, pins);
        self.write(Reg::clkdiv(sm), registers.clkdiv);
    }

    /// Sets the clock divider of state machine `sm`: one step every
    /// `clkdiv + 1 + frac / 256` cycles on average.
    pub fn set_clkdiv(&mut self, sm: u8, clkdiv: u16, frac: u8) {
        self.write(Reg::clkdiv(sm), u32::from(clkdiv) | u32::from(frac) << 16);
    }

    /// Runs one instruction on a state machine through `EXEC`.
    pub fn exec(&mut self, sm: u8, instruction: u16) {
        self.write(Reg::exec(sm), u32::from(instruction));
        self.ticks(4);
    }

    /// Runs the state machines in `mask` and stops the others.
    pub fn enable(&mut self, mask: u8) {
        self.restart(0, mask);
    }

    /// Restarts the state machines in `mask` and runs those in `enable`, in
    /// one write.
    pub fn restart(&mut self, mask: u8, enable: u8) {
        let ctrl = u32::from(mask & 15) << 4 | u32::from(enable & 15);
        self.write(Reg::CTRL, ctrl);
    }
}

impl Harness<'_> {
    /// Runs `body` on a new chip.
    ///
    /// # Errors
    ///
    /// As [`from_runtime`](Self::from_runtime).
    pub fn with_chip(body: impl FnOnce(Harness<'_>)) -> Result<(), Box<dyn Error>> {
        let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
        body(Harness::from_runtime(&runtime)?);
        Ok(())
    }
}

impl Harness<'_> {
    fn is_tx_full(&mut self, sm: u8) -> bool {
        self.read(Reg::FSTAT) >> (16 + sm) & 1 == 1
    }

    fn is_rx_empty(&mut self, sm: u8) -> bool {
        self.read(Reg::FSTAT) >> (8 + sm) & 1 == 1
    }

    /// One transaction: the command then `words`. Returns the words read.
    fn transaction(&mut self, write: bool, reg: Reg, words: &[u32]) -> Vec<u32> {
        self.spi.drive_command(write, reg);
        let read = words
            .iter()
            .map(|&word| self.spi.drive_word(word))
            .collect();
        self.spi.drive_end();
        read
    }
}
