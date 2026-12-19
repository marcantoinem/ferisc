//! FlexRay (ISO 17458) frames at 10, 5 or 2.5 Mbit/s, on the logic side of
//! a FlexRay transceiver (TxD, TxEN low to drive the bus, RxD).
//!
//! A frame on the line is a transmission start sequence (TSS, low for 3 to
//! 15 bits), a frame start sequence (FSS, one high bit), each byte behind
//! a byte start sequence (BSS: high, low) most significant bit first, and
//! a frame end sequence (FES: low, high). The bytes are a 5-byte header
//! with its own CRC-11 ([`header`]), the payload, and a 24-bit frame CRC
//! over header and payload, which the line coder computes on both sides:
//! polynomial `0x5D6DCB`, started at [`CHANNEL_A`] or [`CHANNEL_B`].
//!
//! 10 Mbit/s is 6 clocks per bit at 60 MHz: 6 steps with `CLKDIV` 0. The
//! receiver follows the transmitter's clock on the falling edge of every
//! BSS (resync), as FlexRay receivers do.

use crate::prelude::*;

/// The frame CRC polynomial (24 bits, without its leading term), top-aligned.
pub const CRC24: u32 = 0x5D6D_CB00;
/// The frame CRC's start value on channel A, top-aligned: the word the
/// programs take for it.
pub const CHANNEL_A: u32 = 0xFEDC_BA00;
/// The frame CRC's start value on channel B.
pub const CHANNEL_B: u32 = 0xABCD_EF00;

/// One byte with its byte start sequence: high, low, then the 8 bits.
#[fragment]
fn send_byte() {
    set(pins, 1);
    set(pins, 0);
    x = 7;
    for _ in 0..=x {
        shift_out(pins, 1);
    }
}

/// Transmitter, `steps` steps per bit (2 to 32): OUT and SET start at
/// TxD, and SET's second pin is TxEN (low while the frame is on the bus).
/// The host queues the CRC start value ([`CHANNEL_A`] or [`CHANNEL_B`]),
/// the number of bytes minus one (header and payload), then the bytes,
/// first byte at the top of each word ([`frame`] builds the words). The
/// program sends the TSS (`tss_bits`, 3 to 15), FSS, the bytes, the frame
/// CRC and FES, and lets the bus go one bit later. Set the pins idle
/// (`set(pins, 3)`) before enabling.
#[program(
    out_count = 1,
    set_count = 2,
    shift(autopull, out_right = false),
    coder(tx, crc32, bit_steps = steps, crc_poly32 = CRC24),
    timing(steps = [1, 2, 3, 5, 6]),
)]
pub fn tx(steps: u8, tss_bits: u8) {
    assert!((3..=15).contains(&tss_bits), "flexray::tx: TSS of 3 to 15 bits");
    loop {
        pull();
        crc = osr;
        pull();
        shift_out(y, 32);
        x = tss_bits - 1;
        for _ in 0..=x {
            set(pins, 0); // TSS, and TxEN low
        }
        set(pins, 1); // FSS
        for _ in 0..=y {
            send_byte();
        }
        osr = crc;
        y = 2;
        for _ in 0..=y {
            send_byte();
        }
        set(pins, 0); // FES
        set(pins, 1);
        set(pins, 3); // idle, TxEN high
    }
}

/// Receiver, `steps` steps per bit (4 to 32): IN and `jmp_pin` are RxD
/// (high when the bus is idle). The host queues the CRC start value once,
/// before or after enabling; the program keeps it. For each frame it
/// returns the bytes, 32 bits per word, then a last word with the
/// remaining bytes at its bottom (0 when there are none), then the frame
/// CRC's remainder: 0 when the frame CRC matches. The header's payload
/// length tells the host how many words to read ([`decode`]).
#[program(
    shift(autopush, in_right = false, out_right = false),
    coder(rx, resync, crc32, bit_steps = steps, crc_poly32 = CRC24),
    timing(steps = [1, 2], after_wait = [1, 2]),
)]
pub fn rx(steps: u8) {
    assert!((4..=32).contains(&steps), "flexray::rx: 4 to 32 steps per bit");
    pull(); // the CRC start value, kept in OSR (runs once)
    loop {
        crc = osr;
        wait(pin(0) == 1); // idle
        wait(pin(0) == 0); // TSS
        wait(pin(0) == 1); // FSS
        wait(pin(0) == 0); // the falling edge in the middle of the first BSS
        loop {
            set(pins, 0); // the low half of the BSS (no pin: a line operation only)
            x = 7;
            for _ in 0..=x {
                shift_in(pins, 1);
            }
            set(pins, 0); // the next bit: high for a BSS, low for the FES
            if !jmp_pin() {
                break;
            }
            wait(pin(0) == 0);
        }
        push();
        x = crc;
        isr = x;
        push();
    }
}

/// CRC-11 of a header: polynomial `0x385`, started at `0x1A`, over the
/// sync and startup frame indicators, the frame ID and the payload length.
pub fn header_crc(sync: bool, startup: bool, id: u16, length: u8) -> u16 {
    let bits = (u32::from(sync) << 19) | (u32::from(startup) << 18) | (u32::from(id & 0x7FF) << 7) | u32::from(length & 0x7F);
    let mut crc: u16 = 0x1A;
    for i in (0..20).rev() {
        let top = crc >> 10 & 1 == 1;
        crc = crc << 1 & 0x7FF;
        if top != (bits >> i & 1 == 1) {
            crc ^= 0x385;
        }
    }
    crc
}

/// The 5 header bytes of a frame: indicators (reserved 0, payload
/// preamble 0, null frame indicator 1 for a frame with data), frame ID,
/// payload length in 2-byte words, header CRC, cycle count.
pub fn header(id: u16, sync: bool, startup: bool, payload_words: u8, cycle: u8) -> [u8; 5] {
    let crc = header_crc(sync, startup, id, payload_words);
    let bits: u64 = (1u64 << 37)
        | u64::from(sync) << 36
        | u64::from(startup) << 35
        | u64::from(id & 0x7FF) << 24
        | u64::from(payload_words & 0x7F) << 17
        | u64::from(crc) << 6
        | u64::from(cycle & 0x3F);
    [(bits >> 32) as u8, (bits >> 24) as u8, (bits >> 16) as u8, (bits >> 8) as u8, bits as u8]
}

/// The frame CRC of header and payload, started at `channel` (a
/// top-aligned start value).
pub fn frame_crc(channel: u32, bytes: &[u8]) -> u32 {
    let mut crc = channel >> 8;
    for &byte in bytes {
        for i in (0..8).rev() {
            let top = crc >> 23 & 1 == 1;
            crc = crc << 1 & 0xFF_FFFF;
            if top != (byte >> i & 1 == 1) {
                crc ^= CRC24 >> 8;
            }
        }
    }
    crc
}

/// The words [`tx`] takes for a frame: the CRC start value, the byte
/// count minus one, then header and payload, first byte at the top.
pub fn frame(channel: u32, header: [u8; 5], payload: &[u8]) -> Vec<u32> {
    let bytes: Vec<u8> = header.iter().chain(payload).copied().collect();
    let mut words = vec![channel, bytes.len() as u32 - 1];
    words.extend(bytes.chunks(4).map(|c| c.iter().enumerate().fold(0u32, |w, (i, &b)| w | u32::from(b) << (24 - 8 * i))));
    words
}

/// The number of words [`rx`] returns for a frame whose first word is
/// `first`: its data words and the CRC remainder.
pub fn words_of(first: u32) -> usize {
    let payload_words = (first >> 9 & 0x7F) as usize; // header bits 23..17
    let bytes = 5 + 2 * payload_words + 3;
    bytes / 4 + 2
}

/// A frame from [`rx`]'s words: header, payload and the frame CRC bytes,
/// or `None` if the frame CRC does not match.
pub fn decode(words: &[u32]) -> Option<Vec<u8>> {
    let n = words_of(words[0]);
    let bytes = 5 + 2 * (words[0] >> 9 & 0x7F) as usize + 3;
    if words[n - 1] != 0 {
        return None;
    }
    let mut out: Vec<u8> = words[..bytes / 4].iter().flat_map(|w| w.to_be_bytes()).collect();
    let rest = bytes % 4;
    let last = words[bytes / 4];
    out.extend((0..rest).rev().map(|i| (last >> (8 * i)) as u8));
    Some(out)
}
