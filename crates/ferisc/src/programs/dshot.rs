//! DShot: the digital throttle protocol of drone ESCs (BLHeli_S/32, AM32).
//! A frame is 16 bits, most significant first: an 11-bit throttle value
//! (0 disarmed, 1 to 47 commands, 48 to 2047 throttle), a telemetry
//! request bit and a 4-bit checksum. A bit is high for 3/8 of its period
//! for a 0 and 3/4 for a 1.

use crate::prelude::*;

/// Transmitter on the side-set pin: a bit is 8 steps, high for 3 (0) or 6
/// (1). One frame per word, at the top ([`frame`]); the line rests low
/// between frames, which the ESC needs (2 us or more: the host paces the
/// frames, 1 to 8 kHz usually). Step rates ([`step_hz`]): DShot600 is
/// 4.8 MHz, `CLKDIV` 0x0080000B at 60 MHz (12.5 clocks); DShot300
/// `CLKDIV` 24; DShot150 `CLKDIV` 49.
#[program(side_set = 1, shift(autopull, out_right = false, pull_threshold = 16), timing(steps = [2, 3, 5, 6]))]
pub fn tx() {
    loop {
        shift_out(x, 1).side(0).delay(1);
        if (x == 0).side(1).delay(2) {
            nop().side(0).delay(2);
        } else {
            #[side(1)]
            #[delay(2)]
            continue;
        }
    }
}

/// Step rate of [`tx`] for DShot`rate` (150, 300, 600, 1200): 8 steps a
/// bit of `1 / (rate * 1000)` s.
pub const fn step_hz(rate: u32) -> u64 {
    rate as u64 * 1000 * 8
}

/// The frame for `value` (11 bits: throttle or command) and the telemetry
/// request, at the top of a word.
pub const fn frame(value: u16, telemetry: bool) -> u32 {
    let v = (value & 0x7FF) << 1 | telemetry as u16;
    let crc = (v ^ v >> 4 ^ v >> 8) & 0xF;
    ((v << 4 | crc) as u32) << 16
}
