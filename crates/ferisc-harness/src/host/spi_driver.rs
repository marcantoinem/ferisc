use super::chip_clocker::ChipClocker;
use super::lane_width::LaneWidth;
use super::{Reg, SpiTiming};
use crate::Chip;
use marlin::spade::prelude::*;

/// The level of CS between two transactions.
const DESELECTED: bool = true;

/// Every data lane low.
const NO_LANES: u8 = 0;

/// Drives the host SPI port of a clocked chip, SPI mode 0 and most
/// significant bit first.
pub struct SpiDriver<'a> {
    clocker: ChipClocker<'a>,
    width: LaneWidth,
    timing: SpiTiming,
}

impl<'a> SpiDriver<'a> {
    /// Takes the chip through reset, CS high.
    pub fn new(chip: Chip<'a>) -> Self {
        let mut clocker = ChipClocker::new(chip);
        let chip = clocker.chip_mut();
        chip.ena = 1;
        chip.ui_in = 0b010; // CS high
        chip.uio_in = 0;
        chip.rst_n = 0;
        chip.clk = 0;
        chip.eval();
        clocker.clock_halves(2 * 3);
        clocker.chip_mut().rst_n = 1;
        clocker.clock_halves(2 * 2);
        SpiDriver {
            clocker,
            width: LaneWidth::Single,
            timing: SpiTiming::default(),
        }
    }

    pub fn clocker(&self) -> &ChipClocker<'a> {
        &self.clocker
    }

    pub fn clocker_mut(&mut self) -> &mut ChipClocker<'a> {
        &mut self.clocker
    }

    pub fn timing(&self) -> SpiTiming {
        self.timing
    }

    pub fn set_timing(&mut self, timing: SpiTiming) {
        self.timing = timing;
    }

    pub fn set_width(&mut self, width: LaneWidth) {
        self.width = width;
    }

    /// CS low, the command byte and, for a read, the dummy periods.
    pub fn drive_command(&mut self, write: bool, reg: Reg) {
        self.clocker.clock_halves(self.timing.start_half_ticks);
        self.drive_selected(false, NO_LANES);
        let command = u32::from(write) << 7 | u32::from(reg.address & 0x7F);
        self.drive_periods(command, 8 / self.width.bit_count());
        if !write {
            self.drive_periods(0, self.width.dummy_count());
        }
    }

    /// One word of the transaction in progress. Returns the word read.
    pub fn drive_word(&mut self, out: u32) -> u32 {
        self.drive_periods(out, 32 / self.width.bit_count())
    }

    /// One SCK period per bit of `out` (per nibble in quad mode). The host
    /// changes its lanes on the falling edge and samples MISO just before the
    /// rising edge, so it reads what the previous rising edge launched. Returns
    /// what it read.
    pub fn drive_periods(&mut self, out: u32, count: usize) -> u32 {
        let (width, mask) = (self.width.bit_count(), self.width.lane_mask());
        let mut input = 0;
        for period in (0..count).rev() {
            let lanes = out.checked_shr((period * width) as u32).unwrap_or(0) & mask;
            self.drive_selected(false, lanes as u8);
            input = input << width | (self.lanes() & mask);
            self.drive_selected(true, lanes as u8);
        }
        input
    }

    /// Ends the transaction: SCK low, then CS high for as long as the port
    /// needs, on to the next falling edge of the system clock.
    pub fn drive_end(&mut self) {
        self.drive_selected(false, NO_LANES);
        self.drive_pads(false, DESELECTED, NO_LANES, 2 * SpiTiming::CS_HIGH_CYCLES);
        if self.clocker.chip().clk == 1 {
            self.clocker.clock_half();
        }
    }
}

impl SpiDriver<'_> {
    /// Half a period of SCK, with CS low.
    fn drive_selected(&mut self, sck: bool, lanes: u8) {
        self.drive_pads(sck, !DESELECTED, lanes, self.timing.sck_half_ticks);
    }

    /// Drives the host pads now, between two edges of the system clock, then
    /// lets `half_ticks` go by. `lanes` is {D3, D2, D1, MOSI}.
    fn drive_pads(&mut self, sck: bool, csn: bool, lanes: u8, half_ticks: usize) {
        let mask = self.width.pad_mask();
        let host = u8::from(sck) | u8::from(csn) << 1 | (lanes & 15) << 2;
        let chip = self.clocker.chip_mut();
        chip.ui_in = (chip.ui_in & !mask) | (host & mask);
        chip.eval();
        self.clocker.clock_halves(half_ticks);
    }

    /// {Q3, Q2, Q1, MISO} as the host sees them now.
    fn lanes(&self) -> u32 {
        let uo = u32::from(self.clocker.chip().uo_out);
        ((uo >> 4) & 7) << 1 | uo >> 7
    }
}
