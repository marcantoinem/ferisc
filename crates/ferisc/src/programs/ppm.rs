//! PPM (pulse position modulation) of radio control: the channels of a
//! transmitter's trainer port or an old receiver's sum signal, as the
//! times between short pulses, and a long gap between frames.

use crate::prelude::*;

/// Pulse train: the SET pin is `pulse_level` for a pulse, the other level
/// for the gap after it. Each word is a pulse and its gap, in steps
/// ([`word`]); the line rests at the gap level when the FIFO runs dry.
/// With 1 us steps (`CLKDIV` 59 at 60 MHz) [`frame`] makes the usual 22.5
/// ms frames. Any pulse train: servo pulses are `pulse_level` high.
#[program(set_count = 1, shift(autopull, out_right = true, pull_threshold = 32), timing(steps = [3], data_dependent))]
pub fn tx(pulse_level: bool) {
    let (on, off) = if pulse_level { (1, 0) } else { (0, 1) };
    loop {
        shift_out(x, 16);
        set(pins, on);
        for _ in 0..=x {}
        shift_out(y, 16);
        set(pins, off);
        for _ in 0..=y {}
    }
}

/// A word for [`tx`]: a pulse of `pulse` steps, then a gap of `gap`
/// steps (each 3 to 65,538).
pub const fn word(pulse: u32, gap: u32) -> u32 {
    assert!(pulse >= 3 && pulse - 3 <= 0xFFFF && gap >= 3 && gap - 3 <= 0xFFFF);
    (gap - 3) << 16 | (pulse - 3)
}

/// A frame for [`tx`]: one pulse of `pulse` steps before each channel,
/// whose value is the time to the next pulse, and one more pulse before
/// the sync gap that fills the frame up to `frame` steps.
pub fn frame(channels: &[u32], pulse: u32, frame: u32) -> Vec<u32> {
    let used: u32 = channels.iter().sum();
    channels
        .iter()
        .map(|&c| word(pulse, c - pulse))
        .chain(std::iter::once(word(pulse, frame - used - pulse)))
        .collect()
}
