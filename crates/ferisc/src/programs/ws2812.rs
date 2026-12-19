//! WS2812 ("NeoPixel") and compatible addressable LEDs: one data line, each
//! bit a high pulse whose width tells a 0 from a 1.

use crate::prelude::*;

/// Transmitter on the side-set pin. A bit lasts `t1 + t2 + t3` steps: high
/// for `t1` steps for a 0 and `t1 + t2` for a 1, then low (each 1 to 16).
///
/// The datasheet's 1.25 us bit (0.4 us and 0.8 us high) is exactly
/// `CLKDIV` 0x00800006 (7.5 clocks a step, 8 MHz) with `(3, 4, 3)` at
/// 60 MHz: every bit 75 clocks, high for 0.37 or 0.38 us (0) and 0.87 or
/// 0.88 us (1). Without the fraction, `CLKDIV` 7 gives 1.33 us bits.
///
/// The host queues one LED per word: green, red and blue in bits 31 to 8
/// (24 bits, most significant first). The line rests low between words;
/// a pause of 50 us (280 us for newer parts) latches the colours.
#[program(side_set = 1, shift(autopull, out_right = false, pull_threshold = 24), timing(steps = [t1, t3, t1 + t2, t2 + t3]))]
pub fn tx(t1: u8, t2: u8, t3: u8) {
    assert!(
        [t1, t2, t3].iter().all(|t| (1..=16).contains(t)),
        "ws2812::tx: phases of 1 to 16 steps"
    );
    loop {
        shift_out(x, 1).side(0).delay(t3 - 1);
        if (x == 0).side(1).delay(t1 - 1) {
            nop().side(0).delay(t2 - 1);
        } else {
            #[side(1)]
            #[delay(t2 - 1)]
            continue;
        }
    }
}

/// A word for [`tx`]: one LED's colour.
pub const fn rgb(red: u8, green: u8, blue: u8) -> u32 {
    (green as u32) << 24 | (red as u32) << 16 | (blue as u32) << 8
}

/// SK6812 RGBW and other four-colour parts: [`tx`] with 32 bits per word
/// ([`rgbw`]); SK6812 bit timing is close enough to WS2812's to share
/// `(3, 4, 3)` at 8 MHz (0.3/0.6 us high, 1.25 us bits). WS2811 at 400
/// kHz is [`tx`] at half the step rate.
#[program(side_set = 1, shift(autopull, out_right = false, pull_threshold = 32), timing(steps = [t1, t3, t1 + t2, t2 + t3]))]
pub fn tx_rgbw(t1: u8, t2: u8, t3: u8) {
    assert!(
        [t1, t2, t3].iter().all(|t| (1..=16).contains(t)),
        "ws2812::tx_rgbw: phases of 1 to 16 steps"
    );
    loop {
        shift_out(x, 1).side(0).delay(t3 - 1);
        if (x == 0).side(1).delay(t1 - 1) {
            nop().side(0).delay(t2 - 1);
        } else {
            #[side(1)]
            #[delay(t2 - 1)]
            continue;
        }
    }
}

/// A word for [`tx_rgbw`]: green, red, blue, white.
pub const fn rgbw(red: u8, green: u8, blue: u8, white: u8) -> u32 {
    rgb(red, green, blue) | white as u32
}
