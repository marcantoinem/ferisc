pub mod coder;
pub mod harness;
pub mod spare;
pub mod usb_host;

use marlin::spade::prelude::*;

/// The Tiny Tapeout top level: the whole chip as seen from its pads.
#[spade(src = "src/main.spade", name = "tt_um_marcantoinem_ferisc")]
pub struct Chip;
