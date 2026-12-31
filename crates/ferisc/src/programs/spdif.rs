//! S/PDIF (IEC 60958 consumer) and AES3 digital audio out: biphase-mark coded
//! subframes of 32 time slots, two per stereo frame, with a preamble that
//! breaks the coding to mark subframes and blocks of 192 frames.
//!
//! [`encode`] turns samples into the levels of the half cells, 4 words per
//! stereo frame, and [`tx`] puts one level out per step. 48 kHz is `CLKDIV`
//! 0x00C40008 at 60 MHz (9.765625 clocks a half cell, exact on average, within
//! the jitter receivers lock to); the host streams 6.144 Mbit/s.

use crate::prelude::*;

/// Line output: one half cell per step on the OUT pin, 32 per word, the
/// first at the top.
#[program(out_count = 1, shift(autopull, out_right = false, pull_threshold = 32), timing(steps = [1]))]
pub fn tx() {
    loop {
        shift_out(pins, 1);
    }
}

/// Step rate of [`tx`] for `sample_rate`: 128 half cells per frame.
pub const fn step_hz(sample_rate: u64) -> u64 {
    sample_rate * 128
}

/// The preambles' 8 half cells after a line low (X, Y, Z: B starts a
/// block); after a line high they are inverted.
const PREAMBLE_X: u8 = 0b1110_0010; // M: left channel
const PREAMBLE_Y: u8 = 0b1110_0100; // W: right channel
const PREAMBLE_Z: u8 = 0b1110_1000; // B: left channel, first frame of a block

/// The 28 bits of a subframe after its preamble (slots 4 to 31, first
/// first): 24 audio bits least significant first, validity (0 = valid),
/// user, channel status, even parity.
fn slots(sample: i32, status: bool) -> u32 {
    let audio = sample as u32 & 0xFF_FFFF;
    let bits = audio | (status as u32) << 26;
    bits | ((bits.count_ones() & 1) << 27)
}

/// Codes bits in biphase mark: each starts with a transition, and a 1 has
/// another in its middle.
#[derive(Default)]
pub(super) struct Coder {
    /// The level of the line after the last half cell.
    pub(super) level: bool,
    /// Arrival Usage: the half cells so far.
    pub(super) cells: Vec<bool>,
}

impl Coder {
    fn preamble(&mut self, pattern: u8) {
        for i in (0..8).rev() {
            let cell = pattern >> i & 1 == 1;
            // After a high line the preamble is inverted.
            self.cells.push(cell ^ self.level);
        }
        self.level = *self.cells.last().unwrap_or(&false);
    }

    pub(super) fn bit(&mut self, b: bool) {
        self.level = !self.level;
        self.cells.push(self.level);
        self.level ^= b;
        self.cells.push(self.level);
    }
}

/// The half cells of stereo `frames` (24-bit samples, sign extended in an
/// i32) as words for [`tx`], starting a block of 192 frames, with the
/// consumer channel status `status` (bit 0 of byte 0 first; 192 bits, the
/// rest zeros). Frame 0 of each block of 192 has the B preamble.
pub fn encode(frames: &[(i32, i32)], status: &[u8]) -> Vec<u32> {
    let mut coder = Coder::default();
    for (i, &(left, right)) in frames.iter().enumerate() {
        let n = i % 192;
        let c = status.get(n / 8).is_some_and(|b| b >> (n % 8) & 1 == 1);
        coder.preamble(if n == 0 { PREAMBLE_Z } else { PREAMBLE_X });
        let l = slots(left, c);
        (0..28).for_each(|b| coder.bit(l >> b & 1 == 1));
        coder.preamble(PREAMBLE_Y);
        let r = slots(right, c);
        (0..28).for_each(|b| coder.bit(r >> b & 1 == 1));
    }
    coder
        .cells
        .chunks(32)
        .map(|c| (0..32).fold(0u32, |w, i| w << 1 | u32::from(c.get(i).copied().unwrap_or(false))))
        .collect()
}

/// Consumer channel status for PCM audio at `sample_rate` (44,100, 48,000
/// or 32,000), copy allowed, 24-bit words: the first 5 bytes, bit 0 of
/// each byte sent first (IEC 60958-3 bits 0 to 39).
pub fn consumer_status(sample_rate: u32) -> [u8; 5] {
    let fs = match sample_rate {
        44_100 => 0x00,
        32_000 => 0x03,
        _ => 0x02,
    };
    [0b0000_0100, 0x00, 0x00, fs, 0b0000_1011]
}
