//! DCC (NMRA S-9.1): digital command control of model railways. The track
//! carries a square wave whose half periods tell the bits: 58 us for a 1,
//! 100 us for a 0; a booster (an H-bridge) drives it from two pins.

use crate::prelude::*;

/// Transmitter: the two SET pins drive the H-bridge inputs, always
/// opposite. Steps of 2 us (`CLKDIV` 119 at 60 MHz): a 1 is 29 + 29 steps
/// and a 0 is 50 + 50. The host streams the bits, 32 per word, first at the
/// top ([`pack`]); [`packet`] builds a packet with its preamble. The stream
/// must not run dry: on an empty FIFO the wave stops (a decoder sees a
/// stretched bit), so the host keeps sending idle packets.
#[program(set_count = 2, shift(autopull, out_right = false, pull_threshold = 32), timing(steps = [29, 50]))]
pub fn tx() {
    loop {
        shift_out(x, 1);
        if x == 0 {
            set(pins, 0b01).delay(31);
            nop().delay(17);
            set(pins, 0b10).delay(31);
            nop().delay(15);
        } else {
            set(pins, 0b01).delay(28);
            set(pins, 0b10).delay(25);
        }
    }
}

/// The bits of a packet: a preamble of 14 ones, then each byte after a 0,
/// then their exclusive or (the error detection byte) after a 0, then a 1.
pub fn packet(bytes: &[u8]) -> Vec<bool> {
    let mut bits = vec![true; 14];
    let check = bytes.iter().fold(0u8, |c, &b| c ^ b);
    for &byte in bytes.iter().chain([&check]) {
        bits.push(false);
        bits.extend((0..8).rev().map(|i| byte >> i & 1 == 1));
    }
    bits.push(true);
    bits
}

/// Bits into words for [`tx`], first bit at the top; the last word is
/// padded with ones (preamble bits).
pub fn pack(bits: &[bool]) -> Vec<u32> {
    bits.chunks(32)
        .map(|c| {
            (0..32).fold(0u32, |w, i| w << 1 | u32::from(c.get(i).copied().unwrap_or(true)))
        })
        .collect()
}
