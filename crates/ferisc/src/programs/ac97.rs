//! AC'97 AC-link: the controller side of the serial link to an audio
//! codec. Frames of 256 bits, a 16-bit tag slot then twelve 20-bit slots,
//! 48,000 a second: BIT_CLK at 12.288 MHz. The controller drives SYNC
//! (high for the 16 bits from the one before the tag) and SDATA_OUT on
//! BIT_CLK's rising edge; the codec drives SDATA_IN on the rising edge;
//! both read on the falling edge. Slots 1 and 2 carry register reads and
//! writes, slots 3 and 4 the PCM left and right samples.

use crate::prelude::*;

/// Link with the chip driving BIT_CLK (side-set pin), as a codec in
/// external clock mode (a secondary codec, or a primary one strapped so)
/// takes it: OUT pins SDATA_OUT (first) and SYNC, IN pin SDATA_IN. A bit
/// is two steps, BIT_CLK high then low; 12.288 MHz needs 24.576 M steps a
/// second, `CLKDIV` 2 + 113/256 at 60 MHz. Following the codec's own
/// BIT_CLK instead is beyond the chip: half a bit is 2.4 system clocks.
///
/// The host streams [`frames`]: per bit, SDATA_OUT then SYNC, 16 bits a
/// word, most significant first, so SYNC comes from the host with the
/// data; the frame layout is [`frame_bits`]. SDATA_IN is read as BIT_CLK
/// falls, one bit a step later than SDATA_OUT goes out, and pushed 32 bits
/// a word ([`slots_in`] finds the frames in them). The codec's output delay
/// plus the 2-clock input synchroniser must fit in a step: SDATA_IN holds
/// up to steps of 3 system clocks (BIT_CLK = clk / 6, 10 MHz at 60 MHz);
/// at 12.288 MHz only SDATA_OUT and SYNC are good. The FIFO must not run
/// dry: 768,000 words a second at 48 kHz.
#[program(
    side_set = 1,
    out_count = 2,
    shift(autopull, autopush, out_right = false, in_right = false, pull_threshold = 32, push_threshold = 32),
    timing(steps = [1]),
)]
pub fn link() {
    loop {
        shift_out(pins, 2).side(1);
        shift_in(pins, 1).side(0);
    }
}

/// The 256 bits of a frame, first sent first: the tag (codec ready, one
/// valid bit per slot 1 to 12, codec ID 0), then the twelve 20-bit slots,
/// most significant first. A slot whose value is `None` is not valid and
/// sent as zeros.
pub fn frame_bits(slots: &[Option<u32>; 12]) -> Vec<bool> {
    let mut tag = 0x8000u32;
    for (i, s) in slots.iter().enumerate() {
        if s.is_some() {
            tag |= 1 << (14 - i);
        }
    }
    let mut bits: Vec<bool> = (0..16).rev().map(|i| tag >> i & 1 == 1).collect();
    for s in slots {
        let v = s.unwrap_or(0);
        assert!(v < 1 << 20, "ac97: 20-bit slots");
        bits.extend((0..20).rev().map(|i| v >> i & 1 == 1));
    }
    bits
}

/// Slot 1 for a register write (`read` false) or a read request: the
/// register (even, 0 to 0x7E) at bits 18 to 12.
pub const fn command(register: u8, read: bool) -> u32 {
    (read as u32) << 19 | ((register & 0x7E) as u32) << 12
}

/// Slot 2 for a register write: the 16-bit value at bits 19 to 4.
pub const fn command_data(value: u16) -> u32 {
    (value as u32) << 4
}

/// The words for [`link`]: two lead bits, SYNC low then high, then the
/// frames, with SYNC high from the last bit of a frame through bit 14 of
/// the next, then zeros to a multiple of 32 bits (so that the last
/// SDATA_IN bits are pushed too).
pub fn frames(frames: &[[Option<u32>; 12]]) -> Vec<u32> {
    let mut symbols = vec![(false, false), (false, true)];
    for (n, f) in frames.iter().enumerate() {
        let last = n + 1 == frames.len();
        for (k, b) in frame_bits(f).into_iter().enumerate() {
            symbols.push((b, k <= 14 || (k == 255 && !last)));
        }
    }
    while symbols.len() % 32 != 0 {
        symbols.push((false, false));
    }
    symbols
        .chunks(16)
        .map(|c| c.iter().enumerate().fold(0u32, |w, (i, &(d, s))| w | (u32::from(d) | u32::from(s) << 1) << (30 - 2 * i)))
        .collect()
}

/// The SDATA_IN frames in [`link`]'s RX words: SDATA_IN bit `k` of the
/// stream was read during bit `k` of [`frames`]' stream (the lead bits are
/// bits 0 and 1), so frame `n` is bits `2 + 256 n` to `257 + 256 n`; each
/// frame comes back as its tag and twelve slots.
pub fn slots_in(words: &[u32]) -> Vec<(u16, [u32; 12])> {
    let bits: Vec<bool> = words.iter().flat_map(|w| (0..32).rev().map(move |i| w >> i & 1 == 1)).collect();
    let field = |b: &[bool]| b.iter().fold(0u32, |v, &x| v << 1 | u32::from(x));
    bits[2..]
        .chunks_exact(256)
        .map(|f| {
            let mut slots = [0u32; 12];
            for (i, s) in slots.iter_mut().enumerate() {
                *s = field(&f[16 + 20 * i..36 + 20 * i]);
            }
            (field(&f[..16]) as u16, slots)
        })
        .collect()
}
