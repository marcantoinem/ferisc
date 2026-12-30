//! The setting of one pad.

use super::pad_mode::PadMode;

/// What pad `gpio` reads when the chip does not drive it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PadSetup {
    pub gpio: u32,
    pub mode: PadMode,
    /// The GPIO of a wire, or the number of a bus.
    pub source: u32,
    /// Half a period of a square wave.
    pub half_cycles: u32,
    /// How late a square wave starts.
    pub phase_cycles: u32,
}

impl PadSetup {
    pub fn pulled_up(gpio: u32) -> Self {
        PadSetup {
            gpio,
            mode: PadMode::High,
            source: 0,
            half_cycles: 1,
            phase_cycles: 0,
        }
    }
}
