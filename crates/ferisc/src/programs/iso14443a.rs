//! ISO/IEC 14443 type A (MIFARE, NFC-A): the reader-to-card direction at
//! 106 kbit/s, modified Miller coding. The reader cuts its 13.56 MHz
//! carrier for a pause of about 2.5 us; with bits of 9.44 us (128 carrier
//! cycles), sequence X has its pause in the middle of the bit, Y no pause,
//! Z a pause at the start. A 1 is X; a 0 is Y after a 1 and Z otherwise.
//! A frame starts with Z and ends with a 0 then Y. Bytes go least
//! significant bit first, each followed by an odd parity bit, except in
//! the 7-bit short frames (REQA, WUPA).

use crate::prelude::*;

/// Reader transmitter: the SET pin keys the carrier (high = carrier on,
/// low = pause). Bits of 4 `quarter_steps` steps (5 to 8); a pause is a
/// quarter of a bit. 106 kbit/s is a quarter of 2.36 us: 8 steps at
/// `CLKDIV` 16.7 (16 + 180/256) at 60 MHz.
///
/// The host queues [`frame`]: a word with the number of bits, then the
/// bits in order, most significant first; a word starts each frame. The
/// line is held with no pause for 2 bits after a frame. Drive the pin high
/// (`set(pins, 1)`) before enabling.
#[program(set_count = 1, shift(autopull, out_right = false, pull_threshold = 32), timing(steps = [quarter_steps, quarter_steps + 66, 3 * quarter_steps, 3 * quarter_steps + 66, 5 * quarter_steps, 5 * quarter_steps + 66, 7 * quarter_steps]))]
pub fn reader_tx(quarter_steps: u8) {
    assert!((5..=8).contains(&quarter_steps), "iso14443a::reader_tx: quarters of 5 to 8 steps");
    let q = quarter_steps;
    loop {
        pull();
        shift_out(y, 32);
        // Start once the first bits are in.
        pull();
        // Start of communication: Z.
        set(pins, 0).delay(q - 1);
        set(pins, 1).delay(3 * q - 4);
        'frame: loop {
            // The last bit was a 0 (or the start).
            'after_zero: loop {
                if !dec(y) {
                    break 'frame;
                }
                shift_out(x, 1);
                if x == 0 {
                    // Z.
                    set(pins, 0).delay(q - 1);
                    set(pins, 1).delay(3 * q - 5);
                    continue 'after_zero;
                } else {
                    // X.
                    nop().delay(2 * q - 1);
                    set(pins, 0).delay(q - 1);
                    set(pins, 1).delay(q - 4);
                    // The last bit was a 1.
                    loop {
                        if !dec(y) {
                            break 'frame;
                        }
                        shift_out(x, 1);
                        if x == 0 {
                            // Y.
                            nop().delay(4 * q - 5);
                            continue 'after_zero;
                        } else {
                            // X.
                            nop().delay(2 * q - 1);
                            set(pins, 0).delay(q - 1);
                            set(pins, 1).delay(q - 5);
                        }
                    }
                }
            }
        }
        // End of communication: no pause for 2 bits.
        nop().delay(31);
        nop().delay(31);
    }
}

/// The bits of a standard frame of `bytes`: each byte least significant
/// bit first, then its odd parity bit; then the 0 that ends the frame.
pub fn frame_bits(bytes: &[u8]) -> Vec<bool> {
    let mut bits = Vec::new();
    for &b in bytes {
        bits.extend((0..8).map(|i| b >> i & 1 == 1));
        bits.push(b.count_ones() % 2 == 0);
    }
    bits.push(false);
    bits
}

/// The bits of a short frame: the 7 low bits of `command`, least
/// significant first, then the closing 0.
pub fn short_frame_bits(command: u8) -> Vec<bool> {
    let mut bits: Vec<bool> = (0..7).map(|i| command >> i & 1 == 1).collect();
    bits.push(false);
    bits
}

/// The words for [`reader_tx`] of a frame's `bits` (from [`frame_bits`]
/// or [`short_frame_bits`]).
pub fn frame(bits: &[bool]) -> Vec<u32> {
    let mut words = vec![bits.len() as u32];
    words.extend(bits.chunks(32).map(|c| c.iter().enumerate().fold(0u32, |w, (i, &b)| w | u32::from(b) << (31 - i))));
    words
}

/// ISO 14443-3 commands.
pub const REQA: u8 = 0x26;
pub const WUPA: u8 = 0x52;
pub const ANTICOLLISION_CL1: [u8; 2] = [0x93, 0x20];
pub const HLTA: [u8; 4] = [0x50, 0x00, 0x57, 0xCD];
