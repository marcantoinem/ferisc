//! XY2-100, the digital interface of laser galvanometer scanners: CLOCK at
//! 2 MHz, SYNC, and the X and Y channels (RS-422 pairs through line
//! drivers), a 20-bit frame every 10 us per channel: 3 control bits (001),
//! 16 position bits most significant first, and an even parity bit; SYNC
//! is high for the first 19 bits and low for the parity bit. Data changes
//! as CLOCK rises, the scanner reads it as CLOCK falls.

use crate::prelude::*;

/// Transmitter: OUT pins SYNC, X, Y (3 in a row), side-set CLOCK. A bit is
/// `half_steps` steps (2 to 16) of CLOCK high then low: 15 steps at
/// `CLKDIV` 0 is 2 MHz at 60 MHz. The host queues 2 words per frame
/// ([`frame`]); when the FIFO runs dry CLOCK stops high.
#[program(side_set = 1, out_count = 3, shift(autopull, out_right = true, pull_threshold = 30), timing(steps = [half_steps]))]
pub fn tx(half_steps: u8) {
    assert!((2..=16).contains(&half_steps), "xy2::tx: half bits of 2 to 16 steps");
    loop {
        shift_out(pins, 3).side(1).delay(half_steps - 1);
        nop().side(0).delay(half_steps - 1);
    }
}

/// The 20 bits of a channel's frame for `position`: 001, the position,
/// even parity over the 19 bits before it.
pub fn bits(position: u16) -> [bool; 20] {
    let mut bits = [false; 20];
    bits[2] = true;
    for i in 0..16 {
        bits[3 + i] = position >> (15 - i) & 1 == 1;
    }
    bits[19] = bits[..19].iter().filter(|&&b| b).count() % 2 == 1;
    bits
}

/// The 2 words of a frame for [`tx`]: 10 bits a word, 3 pins a bit (SYNC
/// in the low bit, then X, then Y).
pub fn frame(x: u16, y: u16) -> [u32; 2] {
    let (bx, by) = (bits(x), bits(y));
    let mut words = [0u32; 2];
    for i in 0..20 {
        let sample = u32::from(i < 19) | u32::from(bx[i]) << 1 | u32::from(by[i]) << 2;
        words[i / 10] |= sample << (3 * (i % 10));
    }
    words
}
