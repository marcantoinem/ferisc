//! The chip under test.

use marlin::spade::prelude::*;

/// The Tiny Tapeout top level: the whole chip as seen from its pads.
#[spade(src = "rtl/spade/main.spade", name = "tt_um_marcantoinem_ferisc")]
pub struct Chip;

impl Chip<'_> {
    /// System clock on the Tiny Tapeout board.
    pub const CLOCK_HZ: u64 = 60_000_000;

    /// What the `ID` register reads.
    pub const ID: u32 = 0x4652_000C;

    /// Depth of the TX and RX FIFOs of each state machine (the `slot`
    /// generics in rtl/spade/core.spade).
    pub const FIFO_WORD_COUNTS: [u32; 4] = [8, 8, 8, 8];

    /// Verilator settings the model needs.
    ///
    /// With a FIFO link in both directions the latches of two state machines
    /// form a ring (master, word, the next master, ...). The two clock phases
    /// keep it from ever being transparent all the way round, but Verilator
    /// cannot order such a ring statically and says so (UNOPTFLAT); it then
    /// iterates until the values settle.
    pub fn model_config() -> SpadeModelConfig {
        SpadeModelConfig::default().with_inner(|mut config| {
            config.ignored_warnings.push("UNOPTFLAT".into());
            config
        })
    }

    /// Output GPIO `8 + n`, `uo_out[n]`.
    pub fn output(&self, n: u8) -> bool {
        self.uo_out >> n & 1 == 1
    }

    /// Input GPIO `8 + n`, `ui_in[3 + n]`, as the chip sees it.
    pub fn input(&self, n: u8) -> bool {
        self.ui_in >> (3 + n) & 1 == 1
    }

    /// Bidirectional GPIO `n` as the chip sees it: what the device models
    /// put on `uio_in` is the level of the line.
    pub fn line(&self, n: u8) -> bool {
        self.uio_in >> n & 1 == 1
    }

    /// Bidirectional GPIO `n` as seen on the pad: the chip's level when it
    /// drives it, else what the device models put on `uio_in`.
    pub fn pad(&self, n: u8) -> bool {
        let level = self.uio_out & self.uio_oe | self.uio_in & !self.uio_oe;
        level >> n & 1 == 1
    }

    /// Sets input GPIO `8 + n`.
    pub fn drive(&mut self, n: u8, level: bool) {
        let bit = 3 + n;
        self.ui_in = self.ui_in & !(1 << bit) | u8::from(level) << bit;
    }
}
