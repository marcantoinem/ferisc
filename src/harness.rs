//! Cycle-level test harness: drives the chip's pads and speaks the host SPI
//! protocol, like the RP2350 on the Tiny Tapeout demo board.

use crate::Chip;
use ferisc::Program;
use marlin::spade::prelude::*;

pub mod reg {
    pub const CTRL: u8 = 0x20;
    pub const FSTAT: u8 = 0x21;
    pub const IRQ: u8 = 0x22;
    pub const IRQ_FORCE: u8 = 0x23;
    pub const PADOUT: u8 = 0x24;
    pub const PADIN: u8 = 0x25;
    pub const ID: u8 = 0x26;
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

pub const ID_VALUE: u32 = 0x4652_0005;

/// Depth of the TX and RX FIFOs of each state machine (the `slot` generics in
/// src/core.spade).
pub const FIFO_DEPTHS: [u32; 4] = [8, 8, 4, 4];

/// Pin groups of one state machine (`PINCTRL`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Pins {
    pub out_base: u8,
    pub out_count: u8,
    pub set_base: u8,
    pub set_count: u8,
    pub side_base: u8,
    pub side_count: u8,
    pub in_base: u8,
}

impl Pins {
    pub fn pinctrl(self) -> u32 {
        u32::from(self.out_base & 15)
            | u32::from(self.out_count & 31) << 4
            | u32::from(self.set_base & 15) << 9
            | u32::from(self.set_count & 7) << 13
            | u32::from(self.side_base & 15) << 16
            | u32::from(self.side_count & 7) << 20
            | u32::from(self.in_base & 15) << 24
    }
}

/// Shift configuration of one state machine (`SHIFTCTRL`).
#[derive(Debug, Clone, Copy)]
pub struct Shift {
    pub autopush: bool,
    pub autopull: bool,
    pub in_right: bool,
    pub out_right: bool,
    /// 1 to 32
    pub push_threshold: u8,
    /// 1 to 32
    pub pull_threshold: u8,
}

impl Default for Shift {
    fn default() -> Self {
        Shift {
            autopush: false,
            autopull: false,
            in_right: true,
            out_right: true,
            push_threshold: 32,
            pull_threshold: 32,
        }
    }
}

impl Shift {
    pub fn shiftctrl(self) -> u32 {
        u32::from(self.autopush)
            | u32::from(self.autopull) << 1
            | u32::from(self.in_right) << 2
            | u32::from(self.out_right) << 3
            | u32::from(self.push_threshold & 31) << 8
            | u32::from(self.pull_threshold & 31) << 16
    }
}

/// Line coder configuration of one state machine (`CODECTRL`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Coder {
    /// `out pins` sends coded bits.
    pub tx: bool,
    /// `in pins` receives coded bits.
    pub rx: bool,
    pub nrzi: bool,
    /// Stuff after a run of ones instead of a run of equal levels.
    pub stuff_ones: bool,
    /// Move the next sample to mid-period on every edge of the RX pin.
    pub resync: bool,
    /// Manchester code (IEEE 802.3): `bit_steps` is then half a bit period.
    pub manchester: bool,
    /// Run length that calls for a stuff bit, 0 for no stuffing.
    pub stuff_len: u8,
    /// Bit period in state machine steps, 1 to 32.
    pub bit_steps: u8,
    /// CRC polynomial, top-aligned in 16 bits, without its leading term.
    pub crc_poly: u16,
    /// CRC-32 of IEEE 802.3 (polynomial 0x04C11DB7) instead of `crc_poly`.
    pub crc32: bool,
}

impl Coder {
    pub fn codectrl(self) -> u32 {
        u32::from(self.tx)
            | u32::from(self.rx) << 1
            | u32::from(self.nrzi) << 2
            | u32::from(self.stuff_ones) << 3
            | u32::from(self.stuff_len & 7) << 4
            | u32::from(self.resync) << 7
            | u32::from(self.bit_steps.max(1) - 1 & 31) << 8
            | u32::from(self.manchester) << 13
            | u32::from(self.crc32) << 14
            | u32::from(self.crc_poly) << 16
    }
}

/// Everything needed to start one state machine.
#[derive(Debug, Clone, Copy, Default)]
pub struct SmSetup {
    pub clkdiv: u16,
    pub jmp_pin: u8,
    pub pins: Pins,
    pub shift: Shift,
    pub coder: Coder,
}

/// SCK half period in system clock cycles (SCK = clk / 8).
pub const SPI_HALF_PERIOD: usize = 4;

pub struct Harness<'a> {
    pub chip: Chip<'a>,
    pub cycle: u64,
    /// External logic run before every rising edge: sees the outputs and
    /// may drive `ui_in`/`uio_in` bits that the host bridge does not use.
    pub external: Option<Box<dyn FnMut(&mut Chip<'a>, u64) + 'a>>,
    /// Called after every rising edge, for sampling outputs.
    pub monitor: Option<Box<dyn FnMut(&Chip<'a>, u64) + 'a>>,
    /// Data words go on 4 lanes (HOST_CFG[0] set).
    pub quad: bool,
    /// Last value written to HOST_CFG.
    pub host_cfg: u32,
}

impl<'a> Harness<'a> {
    pub fn new(chip: Chip<'a>) -> Self {
        let mut h = Harness { chip, cycle: 0, external: None, monitor: None, quad: false, host_cfg: 0 };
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

    /// One 32-bit word in quad mode: 8 nibbles, MSB first. Lane 0 is
    /// MOSI/MISO, lanes 3..1 are ui[5:3] and uo[6:4].
    fn spi_quad_word(&mut self, out: u32) -> u32 {
        let mut input = 0u32;
        for n in (0..8).rev() {
            let nib = (out >> (4 * n)) & 15;
            self.chip.ui_in = (self.chip.ui_in & !0b0011_1000) | ((nib as u8 >> 1) << 3);
            self.set_host_pins(false, false, nib & 1 == 1);
            self.ticks(SPI_HALF_PERIOD);
            let uo = u32::from(self.chip.uo_out);
            input = input << 4 | ((uo >> 4) & 7) << 1 | uo >> 7;
            self.set_host_pins(true, false, nib & 1 == 1);
            self.ticks(SPI_HALF_PERIOD);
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
            self.ticks(SPI_HALF_PERIOD);
            // Host samples MISO at the rising edge.
            input = input << 1 | (self.chip.uo_out >> 7);
            self.set_host_pins(true, false, mosi);
            self.ticks(SPI_HALF_PERIOD);
        }
        input
    }

    /// One transaction: command byte then words. Returns the words read.
    pub fn transaction(&mut self, write: bool, addr: u8, words: &[u32]) -> Vec<u32> {
        self.set_host_pins(false, true, false);
        self.ticks(SPI_HALF_PERIOD);
        self.set_host_pins(false, false, false);
        self.ticks(SPI_HALF_PERIOD);
        self.spi_byte(u8::from(write) << 7 | (addr & 0x7F));
        let mut read = Vec::with_capacity(words.len());
        for &word in words {
            let value = if self.quad {
                self.spi_quad_word(word)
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
        self.ticks(SPI_HALF_PERIOD);
        self.set_host_pins(false, true, false);
        self.ticks(SPI_HALF_PERIOD);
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

    /// Configures a state machine for `program` and points it at `start`.
    pub fn configure(&mut self, sm: u8, program: &Program, setup: SmSetup) {
        let mut pins = setup.pins;
        pins.side_count = program.side_count;
        self.write(reg::clkdiv(sm), u32::from(setup.clkdiv));
        self.write(reg::execctrl(sm), program.execctrl(setup.jmp_pin));
        self.write(reg::shiftctrl(sm), setup.shift.shiftctrl());
        self.write(reg::pinctrl(sm), pins.pinctrl());
        self.write(reg::codectrl(sm), setup.coder.codectrl());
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
