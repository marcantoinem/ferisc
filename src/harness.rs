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
    /// `[2:0]` page of 32 words seen at 0..31, `[7:4]` state machines.
    pub const IMEM_PAGE: u8 = 0x4C;
    pub const HOST_CFG: u8 = 0x4D;
}

pub const ID_VALUE: u32 = 0x4652_0007;

/// Depth of the TX and RX FIFOs of each state machine (the `slot` generics in
/// src/core.spade).
pub const FIFO_DEPTHS: [u32; 4] = [8, 8, 4, 4];

/// What the board decides for one state machine: where its pin groups sit
/// and its clock divider. Everything else comes with the program.
#[derive(Debug, Clone, Copy, Default)]
pub struct SmSetup {
    pub clkdiv: u16,
    pub pins: Pins,
}

/// SCK half period in system clock cycles (SCK = clk / 8), the rate
/// docs/info.md guarantees.
pub const SPI_HALF_PERIOD: usize = 4;

pub struct Harness<'a> {
    pub chip: Chip<'a>,
    pub cycle: u64,
    /// External logic run before every rising edge: sees the outputs and
    /// may drive `ui_in`/`uio_in` bits that the host bridge does not use.
    pub external: Option<Box<dyn FnMut(&mut Chip<'a>, u64) + 'a>>,
    /// Called after every rising edge, for sampling outputs.
    pub monitor: Option<Box<dyn FnMut(&Chip<'a>, u64) + 'a>>,
    /// The command byte and data words go on 4 lanes (HOST_CFG[0] set).
    pub quad: bool,
    /// SCK half period in system clock cycles, [`SPI_HALF_PERIOD`] unless
    /// a test runs the host link faster (3: SCK = clk / 6).
    pub spi_half_period: usize,
    /// Last value written to HOST_CFG.
    pub host_cfg: u32,
}

impl<'a> Harness<'a> {
    pub fn new(chip: Chip<'a>) -> Self {
        let mut h = Harness { chip, cycle: 0, external: None, monitor: None, quad: false, host_cfg: 0, spi_half_period: SPI_HALF_PERIOD };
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

    pub fn tick(&mut self) {
        if let Some(f) = self.external.as_mut() {
            f(&mut self.chip, self.cycle);
        }
        self.chip.clk = 1;
        self.chip.eval();
        self.cycle += 1;
        if let Some(f) = self.monitor.as_mut() {
            f(&self.chip, self.cycle);
        }
        self.chip.clk = 0;
        self.chip.eval();
    }

    pub fn ticks(&mut self, n: usize) {
        for _ in 0..n {
            self.tick();
        }
    }

    fn set_host_pins(&mut self, sck: bool, csn: bool, mosi: bool) {
        let host = u8::from(sck) | u8::from(csn) << 1 | u8::from(mosi) << 2;
        self.chip.ui_in = (self.chip.ui_in & !0b111) | host;
    }

    /// `nibbles` nibbles of `out` in quad mode, MSB first: 8 for a word, 2
    /// for the command byte. Lane 0 is MOSI/MISO, lanes 3..1 are ui[5:3] and
    /// uo[6:4].
    fn spi_quad(&mut self, out: u32, nibbles: u32) -> u32 {
        let mut input = 0u32;
        for n in (0..nibbles).rev() {
            let nib = (out >> (4 * n)) & 15;
            self.chip.ui_in = (self.chip.ui_in & !0b0011_1000) | ((nib as u8 >> 1) << 3);
            self.set_host_pins(false, false, nib & 1 == 1);
            self.ticks(self.spi_half_period);
            let uo = u32::from(self.chip.uo_out);
            input = input << 4 | ((uo >> 4) & 7) << 1 | uo >> 7;
            self.set_host_pins(true, false, nib & 1 == 1);
            self.ticks(self.spi_half_period);
        }
        input
    }

    /// Switches the host link between single and quad mode.
    pub fn set_quad(&mut self, on: bool) {
        self.host_cfg = self.host_cfg & !1 | u32::from(on);
        self.write(reg::HOST_CFG, self.host_cfg);
        self.quad = on;
    }

    /// One SPI byte, MSB first, mode 0. Returns the byte read on MISO.
    fn spi_byte(&mut self, out: u8) -> u8 {
        let mut input = 0u8;
        for bit in (0..8).rev() {
            let mosi = (out >> bit) & 1 == 1;
            self.set_host_pins(false, false, mosi);
            self.ticks(self.spi_half_period);
            // Host samples MISO at the rising edge.
            input = input << 1 | (self.chip.uo_out >> 7);
            self.set_host_pins(true, false, mosi);
            self.ticks(self.spi_half_period);
        }
        input
    }

    /// One transaction: command byte then words. Returns the words read.
    pub fn transaction(&mut self, write: bool, addr: u8, words: &[u32]) -> Vec<u32> {
        self.set_host_pins(false, true, false);
        self.ticks(self.spi_half_period);
        self.set_host_pins(false, false, false);
        self.ticks(self.spi_half_period);
        let command = u8::from(write) << 7 | (addr & 0x7F);
        if self.quad {
            self.spi_quad(u32::from(command), 2);
        } else {
            self.spi_byte(command);
        }
        let mut read = Vec::with_capacity(words.len());
        for &word in words {
            let value = if self.quad {
                self.spi_quad(word, 8)
            } else {
                let mut value = 0u32;
                for byte in word.to_be_bytes() {
                    value = value << 8 | u32::from(self.spi_byte(byte));
                }
                value
            };
            read.push(value);
        }
        self.set_host_pins(false, false, false);
        self.ticks(self.spi_half_period);
        self.set_host_pins(false, true, false);
        self.ticks(self.spi_half_period);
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
        self.write(reg::CTRL, u32::from(mask & 15) << 4 | u32::from(enable & 15));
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
