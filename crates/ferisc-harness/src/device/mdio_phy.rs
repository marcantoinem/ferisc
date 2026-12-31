use super::MdioFrame;
use crate::{BitOrder, Chip};

/// A clause 22 PHY with 32 registers, on MDIO (GPIO 0, pull-up, open drain)
/// and MDC (GPIO 8).
pub struct MdioPhy {
    address: u8,
    registers: [u16; 32],
    /// Arrival Usage: every frame received.
    frames: Vec<MdioFrame>,
    mdc: bool,
    /// Ones in a row, before a frame.
    preamble: usize,
    /// Arrival Usage: the frame so far, from its start; empty between frames.
    bits: Vec<bool>,
    /// Whether the PHY pulls MDIO low.
    is_pulling: bool,
}

impl MdioPhy {
    /// Ones that must come before a start of frame.
    const PREAMBLE_BITS: usize = 32;

    pub fn new(address: u8, registers: [u16; 32]) -> Self {
        MdioPhy {
            address,
            registers,
            frames: Vec::new(),
            mdc: false,
            preamble: 0,
            bits: Vec::new(),
            is_pulling: false,
        }
    }

    pub fn registers(&self) -> &[u16; 32] {
        &self.registers
    }

    /// Every frame since the start, for this PHY or another.
    pub fn frames(&self) -> &[MdioFrame] {
        &self.frames
    }

    /// One system clock: samples MDIO on a rising edge of MDC and sets the
    /// line.
    pub fn clock(&mut self, chip: &mut Chip<'_>) {
        let controller_pulls = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
        let mdc = chip.output(0);
        if mdc && !self.mdc {
            self.sample(!controller_pulls && !self.is_pulling);
        }
        self.mdc = mdc;
        let line = !controller_pulls && !self.is_pulling;
        chip.uio_in = (chip.uio_in & !1) | u8::from(line);
    }
}

impl MdioPhy {
    fn sample(&mut self, line: bool) {
        if self.bits.is_empty() {
            return self.look_for_start(line);
        }
        self.bits.push(line);
        self.answer();
        self.end_frame();
    }

    fn look_for_start(&mut self, line: bool) {
        if line {
            self.preamble += 1;
            return;
        }
        if self.preamble >= Self::PREAMBLE_BITS {
            self.bits.push(false);
        }
        self.preamble = 0;
    }

    /// Drives the next bit of a read: the second bit of the turnaround, a 0,
    /// then the register.
    fn answer(&mut self) {
        let Some(index) = self.bits.len().checked_sub(MdioFrame::ADDRESSED_BITS + 1) else {
            return;
        };
        let frame = MdioFrame::from_bits(&self.bits);
        if frame.op != MdioFrame::READ || frame.phy != self.address {
            return;
        }
        let value = self.registers[usize::from(frame.register)];
        let bits = BitOrder::MsbFirst.to_word_bits(u32::from(value), 17);
        self.is_pulling = bits.get(index) == Some(&false);
    }

    fn end_frame(&mut self) {
        if self.bits.len() < MdioFrame::BITS {
            return;
        }
        let frame = MdioFrame::from_bits(&self.bits);
        if frame.op == MdioFrame::WRITE && frame.phy == self.address {
            self.registers[usize::from(frame.register)] = frame.data;
        }
        self.frames.push(frame);
        self.bits.clear();
        self.is_pulling = false;
    }
}
