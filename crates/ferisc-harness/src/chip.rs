//! The chip under test.

use marlin::spade::prelude::*;

/// The Tiny Tapeout top level: the whole chip as seen from its pads.
#[spade(src = "src/main.spade", name = "tt_um_marcantoinem_ferisc")]
pub struct Chip;

impl Chip<'_> {
    /// System clock on the Tiny Tapeout board.
    pub const CLOCK_HZ: u64 = 60_000_000;

    /// What the `ID` register reads.
    pub const ID: u32 = 0x4652_000C;

    /// Depth of the TX and RX FIFOs of each state machine (the `slot`
    /// generics in src/core.spade).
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
}
