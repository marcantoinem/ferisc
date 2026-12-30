//! Cycle-level test harness: drives the chip's pads and speaks the host SPI
//! protocol, like the RP2350 on the Tiny Tapeout demo board.

use crate::Chip;
use ferisc::Program;
use ferisc::config::Pins;
use marlin::spade::prelude::*;

/// Verilator settings for the chip. With a FIFO link in both directions the
/// latches of two state machines form a ring (master, word, the next master,
/// ...). The two clock phases keep it from ever being transparent all the
/// way round, but Verilator cannot order such a ring statically and says so
/// (UNOPTFLAT); it then iterates until the values settle.
pub fn model_config() -> SpadeModelConfig {
    SpadeModelConfig::default().with_inner(|mut config| {
        config.ignored_warnings.push("UNOPTFLAT".into());
        config
    })
}

pub mod reg {
    pub const CTRL: u8 = 0x20;
    pub const FSTAT: u8 = 0x21;
    pub const IRQ: u8 = 0x22;
    pub const IRQ_FORCE: u8 = 0x23;
    pub const PADOUT: u8 = 0x24;
    pub const PADIN: u8 = 0x25;
    pub const ID: u8 = 0x26;
    /// Sticky FIFO events, write 1 to clear: `[3:0]` host read an empty RX
    /// FIFO, `[11:8]` RX stall or drop, `[19:16]` host write to a full TX
    /// FIFO, `[27:24]` TX stall.
    pub const FDEBUG: u8 = 0x27;
    /// The shared clock.
    pub const TIME: u8 = 0x4E;
    pub const fn txf(sm: u8) -> u8 {
        0x28 + sm
    }
    pub const fn rxf(sm: u8) -> u8 {
        0x2C + sm
    }
    pub const fn clkdiv(sm: u8) -> u8 {
        0x30 + 4 * sm
    }
    pub const fn execctrl(sm: u8) -> u8 {
        0x31 + 4 * sm
    }
    pub const fn shiftctrl(sm: u8) -> u8 {
        0x32 + 4 * sm
    }
    pub const fn pinctrl(sm: u8) -> u8 {
        0x33 + 4 * sm
    }
    pub const fn pc(sm: u8) -> u8 {
        0x40 + sm
    }
    pub const fn exec(sm: u8) -> u8 {
        0x44 + sm
    }
    pub const fn codectrl(sm: u8) -> u8 {
        0x48 + sm
    }
    /// Polynomial of the 32-bit CRC, IEEE 802.3 after reset.
    pub const fn crcpoly(sm: u8) -> u8 {
        0x50 + sm
    }
    /// `[2:0]` page of 32 words seen at 0..31, `[7:4]` state machines.
    pub const IMEM_PAGE: u8 = 0x4C;
    pub const HOST_CFG: u8 = 0x4D;
}

pub const ID_VALUE: u32 = 0x4652_000C;

/// System clock of the chip on the Tiny Tapeout board.
pub const CLOCK_HZ: u64 = 60_000_000;

/// Depth of the TX and RX FIFOs of each state machine (the `slot` generics in
/// src/core.spade).
pub const FIFO_DEPTHS: [u32; 4] = [8, 8, 8, 8];

/// What the board decides for one state machine: where its pin groups sit
/// and its clock divider. Everything else comes with the program.
#[derive(Debug, Clone, Copy, Default)]
pub struct SmSetup {
    pub clkdiv: u16,
    pub pins: Pins,
}

/// How the host clocks SCK, in half periods of the system clock. SCK edges
/// fall between the edges of the system clock, never on them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpiTiming {
    /// SCK half period: 1 is SCK = clk, the fastest the port allows; 2 is
    /// clk / 2; an odd value makes SCK drift across the system clock.
    pub half: usize,
    /// Half periods of the system clock by which the transaction starts
    /// late: 1 moves the SCK edges to the other half of the clock period.
    pub offset: usize,
}

impl Default for SpiTiming {
    fn default() -> Self {
        SpiTiming { half: 1, offset: 0 }
    }
}

/// System clock cycles that CS stays high after a transaction: what the
/// port needs (docs/host-interface.md), so that a write has taken effect when
/// `transaction` returns.
pub const SPI_CS_HIGH: usize = 4;

/// Dummy SCK edges of a read, between the command and the first word.
pub const fn spi_dummy_edges(quad: bool) -> usize {
    if quad { 6 } else { 8 }
}

/// External logic run before every rising edge: [`Harness::external`].
pub type External<'a> = Box<dyn FnMut(&mut Chip<'a>, u64) + 'a>;
/// Sampling after every rising edge: [`Harness::monitor`].
pub type Monitor<'a> = Box<dyn FnMut(&Chip<'a>, u64) + 'a>;

pub struct Harness<'a> {
    pub chip: Chip<'a>,
    pub cycle: u64,
    /// External logic run before every rising edge: sees the outputs and
    /// may drive `ui_in`/`uio_in` bits that the host bridge does not use.
    pub external: Option<External<'a>>,
    /// Called after every rising edge, for sampling outputs.
    pub monitor: Option<Monitor<'a>>,
    /// The command byte and data words go on 4 lanes (HOST_CFG[0] set).
    pub quad: bool,
    /// Last value written to HOST_CFG.
    pub host_cfg: u32,
    /// SCK speed and phase of the following transactions.
    pub spi: SpiTiming,
}

impl<'a> Harness<'a> {
    pub fn new(chip: Chip<'a>) -> Self {
        let mut h = Harness {
            chip,
            cycle: 0,
            external: None,
            monitor: None,
            quad: false,
            host_cfg: 0,
            spi: SpiTiming::default(),
        };
        h.chip.ena = 1;
        h.chip.ui_in = 0b010; // CS high
        h.chip.uio_in = 0;
        h.chip.rst_n = 0;
        h.chip.clk = 0;
        h.chip.eval();
        h.ticks(3);
        h.chip.rst_n = 1;
        h.ticks(2);
        h
    }

    /// One system clock cycle. The clock is low before and after.
    pub fn tick(&mut self) {
        self.half_tick();
        self.half_tick();
    }

    /// Half a system clock cycle: the next clock edge.
    fn half_tick(&mut self) {
        if self.chip.clk == 0 {
            if let Some(f) = self.external.as_mut() {
                f(&mut self.chip, self.cycle);
            }
            self.chip.clk = 1;
            self.chip.eval();
            self.cycle += 1;
            if let Some(f) = self.monitor.as_mut() {
                f(&self.chip, self.cycle);
            }
        } else {
            self.chip.clk = 0;
            self.chip.eval();
        }
    }

    pub fn ticks(&mut self, n: usize) {
        for _ in 0..n {
            self.tick();
        }
    }

    /// Drives the host pins now, between two edges of the system clock, then
    /// lets `halves` half periods of the system clock pass. `lanes` is
    /// {D3, D2, D1, MOSI}; in single mode D3..D1 are general inputs and keep
    /// their level.
    fn host_pins(&mut self, sck: bool, csn: bool, lanes: u8, halves: usize) {
        let mask = if self.quad { 0b0011_1111 } else { 0b0000_0111 };
        let host = u8::from(sck) | u8::from(csn) << 1 | (lanes & 15) << 2;
        self.chip.ui_in = (self.chip.ui_in & !mask) | (host & mask);
        self.chip.eval();
        for _ in 0..halves {
            self.half_tick();
        }
    }

    /// {Q3, Q2, Q1, MISO} as the host sees them now.
    fn host_lanes(&self) -> u32 {
        let uo = u32::from(self.chip.uo_out);
        ((uo >> 4) & 7) << 1 | uo >> 7
    }

    /// One SCK period per bit of `out` (per nibble in quad mode), MSB first:
    /// the host changes its lanes on the falling edge and samples MISO just
    /// before the rising edge, so what it reads was launched by the previous
    /// rising edge. Returns what it read.
    fn spi_clock(&mut self, out: u32, edges: usize) -> u32 {
        let width = if self.quad { 4 } else { 1 };
        let mut input = 0u32;
        for n in (0..edges).rev() {
            let lanes = if n * width < 32 {
                (out >> (n * width)) as u8 & ((1 << width) - 1)
            } else {
                0
            };
            self.host_pins(false, false, lanes, self.spi.half);
            input = input << width | (self.host_lanes() & ((1 << width) - 1));
            self.host_pins(true, false, lanes, self.spi.half);
        }
        input
    }

    /// Switches the host link between single and quad mode.
    pub fn set_quad(&mut self, on: bool) {
        self.host_cfg = self.host_cfg & !1 | u32::from(on);
        self.write(reg::HOST_CFG, self.host_cfg);
        self.quad = on;
    }

    /// Starts a transaction: CS low, the command byte and, for a read, the
    /// dummy edges.
    pub fn spi_begin(&mut self, write: bool, addr: u8) {
        for _ in 0..self.spi.offset {
            self.half_tick();
        }
        self.host_pins(false, false, 0, self.spi.half);
        let command = u32::from(write) << 7 | u32::from(addr & 0x7F);
        self.spi_clock(command, if self.quad { 2 } else { 8 });
        if !write {
            self.spi_clock(0, spi_dummy_edges(self.quad));
        }
    }

    /// One word of the transaction in progress. Returns the word read.
    pub fn spi_word(&mut self, out: u32) -> u32 {
        self.spi_clock(out, if self.quad { 8 } else { 32 })
    }

    /// The first `edges` SCK periods of a word. Returns what was read.
    pub fn spi_edges(&mut self, out: u32, edges: usize) -> u32 {
        self.spi_clock(out, edges)
    }

    /// Ends the transaction: SCK low, CS high for `SPI_CS_HIGH` cycles, on
    /// to the next falling edge of the system clock.
    pub fn spi_end(&mut self) {
        self.host_pins(false, false, 0, self.spi.half);
        self.host_pins(false, true, 0, 2 * SPI_CS_HIGH);
        if self.chip.clk == 1 {
            self.half_tick();
        }
    }

    /// One transaction: command byte then words. Returns the words read.
    pub fn transaction(&mut self, write: bool, addr: u8, words: &[u32]) -> Vec<u32> {
        self.spi_begin(write, addr);
        let read = words.iter().map(|&word| self.spi_word(word)).collect();
        self.spi_end();
        read
    }

    pub fn write(&mut self, addr: u8, value: u32) {
        self.transaction(true, addr, &[value]);
    }

    pub fn write_burst(&mut self, addr: u8, values: &[u32]) {
        self.transaction(true, addr, values);
    }

    pub fn read(&mut self, addr: u8) -> u32 {
        self.transaction(false, addr, &[0])[0]
    }

    pub fn read_burst(&mut self, addr: u8, count: usize) -> Vec<u32> {
        self.transaction(false, addr, &vec![0; count])
    }

    /// Loads a program at its origin (address 0 unless it was relocated) in
    /// every state machine's memory.
    pub fn load(&mut self, program: &Program) {
        self.load_into(0b1111, program);
    }

    /// Loads `program` like [`load_into`](Self::load_into) only if it keeps
    /// `contract` on every path ([`Contract::certify`](ferisc::timing::Contract::certify)); a refused
    /// program is not written to the chip.
    pub fn load_certified(&mut self, mask: u8, program: &Program, contract: &ferisc::timing::Contract) -> Result<(), ferisc::timing::Refusal> {
        contract.certify(program)?;
        self.load_into(mask, program);
        Ok(())
    }

    /// Loads a program at its origin in the memories of the state machines in
    /// `mask`, one burst per 32-word page.
    pub fn load_into(&mut self, mask: u8, program: &Program) {
        let words: Vec<u32> = program.instructions.iter().map(|&i| u32::from(i)).collect();
        let mut address = usize::from(program.origin);
        let mut rest = &words[..];
        while !rest.is_empty() {
            let (page, offset) = (address / 32, address % 32);
            let (chunk, tail) = rest.split_at(rest.len().min(32 - offset));
            self.write(reg::IMEM_PAGE, u32::from(mask & 15) << 4 | page as u32);
            self.write_burst(offset as u8, chunk);
            address += chunk.len();
            rest = tail;
        }
        self.write(reg::IMEM_PAGE, 0xF0);
    }

    /// Writes the control registers of state machine `sm` for `program`.
    pub fn configure(&mut self, sm: u8, program: &Program, setup: SmSetup) {
        let r = program.registers(setup.clkdiv, setup.pins);
        self.write(reg::clkdiv(sm), r.clkdiv);
        self.write(reg::execctrl(sm), r.execctrl);
        self.write(reg::shiftctrl(sm), r.shiftctrl);
        self.write(reg::pinctrl(sm), r.pinctrl);
        self.write(reg::codectrl(sm), r.codectrl);
        self.write(reg::crcpoly(sm), r.crcpoly);
    }

    /// Like [`configure`](Self::configure), with the clock divider for one
    /// step at `step_hz` (fraction included) at [`CLOCK_HZ`].
    pub fn configure_at(&mut self, sm: u8, program: &Program, step_hz: u64, pins: Pins) {
        self.configure(sm, program, SmSetup { clkdiv: 0, pins });
        let r = program.registers_at(CLOCK_HZ, step_hz, pins);
        self.write(reg::clkdiv(sm), r.clkdiv);
    }

    /// Sets the clock divider of state machine `sm`: one step every
    /// `clkdiv + 1 + frac / 256` cycles on average.
    pub fn set_clkdiv(&mut self, sm: u8, clkdiv: u16, frac: u8) {
        self.write(reg::clkdiv(sm), u32::from(clkdiv) | u32::from(frac) << 16);
    }

    /// Runs one instruction on a state machine through `EXEC`.
    pub fn exec(&mut self, sm: u8, instruction: u16) {
        self.write(reg::exec(sm), u32::from(instruction));
        self.ticks(4);
    }

    pub fn enable(&mut self, mask: u8) {
        self.write(reg::CTRL, u32::from(mask & 15));
    }

    pub fn restart(&mut self, mask: u8, enable: u8) {
        self.write(
            reg::CTRL,
            u32::from(mask & 15) << 4 | u32::from(enable & 15),
        );
    }

    pub fn uio_out(&self) -> u8 {
        self.chip.uio_out
    }

    pub fn uio_oe(&self) -> u8 {
        self.chip.uio_oe
    }

    /// GPIO outputs 8 to 14.
    pub fn uo(&self) -> u8 {
        self.chip.uo_out & 0x7F
    }
}
