//! MIL-STD-1553B, the avionics data bus: 1 Mbit/s Manchester II words on a
//! transformer-coupled pair, usually doubled (bus A and bus B) for
//! redundancy. A word is 20 bit times: a sync of 3 bit times that breaks
//! the Manchester code on purpose (1.5 bits positive then 1.5 negative for
//! a command or status word, the reverse for a data word), 16 data bits,
//! most significant first, and an odd parity bit. A one is positive then
//! negative.
//!
//! [`tx`] and [`rx`] use one state machine each and one line coder each,
//! so a chip watches and drives both buses at once on its four state
//! machines. The line coder computes the parity as a 1-bit CRC.
//!
//! 1 Mbit/s at 60 MHz: a half bit is 30 clocks, 10 steps of 3 clocks
//! (`CLKDIV` 2, `half_steps` 10).

use crate::prelude::*;

/// Transmitter's SET values, with OUT and SET on TX- then TX+ (the inputs
/// of the bus driver): the pair positive, negative, idle.
pub const POSITIVE: u8 = 0b10;
pub const NEGATIVE: u8 = 0b01;
pub const IDLE: u8 = 0b00;

/// The odd parity bit as a 1-bit CRC: polynomial x + 1, at the top.
const PARITY: u16 = 0x8000;

/// Transmitter, `half_steps` steps per half bit (1 to 32). OUT and SET
/// are TX- then TX+.
///
/// The host queues one word per FIFO word, from [`word`]: the sync type in
/// bit 31 and the 16 data bits below it. Words queued together go out back
/// to back, as one message; the pair goes idle when the FIFO is empty.
#[program(
    out_count = 2,
    set_count = 2,
    shift(out_right = false),
    coder(tx, manchester, bit_steps = half_steps, crc_poly = PARITY),
    timing(steps = [1, 2, 3, 4, 5, 7]),
)]
pub fn tx(half_steps: u8) {
    loop {
        pull();
        shift_out(x, 1);
        if x == 0 {
            // Data sync: negative then positive, 1.5 bits each.
            set(pins, NEGATIVE);
            set(pins, NEGATIVE);
            set(pins, NEGATIVE);
            set(pins, POSITIVE);
            set(pins, POSITIVE);
            set(pins, POSITIVE);
        } else {
            set(pins, POSITIVE);
            set(pins, POSITIVE);
            set(pins, POSITIVE);
            set(pins, NEGATIVE);
            set(pins, NEGATIVE);
            set(pins, NEGATIVE);
        }
        // Odd parity: the CRC register at 1 in its top bit only (the lower
        // bits must stay 0, or they shift up into the parity).
        x = 1;
        crc = reverse(x);
        y = 15;
        for _ in 0..=y {
            shift_out(pins, 1); // the line coder's Manchester, sent inverted: a one is positive first
        }
        osr = crc;
        shift_out(pins, 1);
        x = !status;
        if x == 0 {
            set(pins, IDLE); // after the parity bit's second half
        }
    }
}

/// Receiver, `half_steps` steps per half bit (2 to 12). IN starts at the
/// positive output of the bus receiver, the negative one is the next GPIO
/// (both low while the bus is idle); `jmp_pin` is the positive one too.
///
/// For each word it returns 19 bits, at the bottom of a FIFO word: the
/// sync type (1 command or status, 0 data), the 16 data bits and the
/// parity bit, all inverted, then 0 when the parity is right. [`decode`]
/// gives them back. A Manchester error in a data bit sets IRQ flag
/// `4 + n`; the parity usually catches it too.
#[program(
    shift(in_right = false),
    coder(rx, manchester, resync, bit_steps = half_steps, crc_poly = PARITY),
    timing(steps = [2, 3, 5, 5 * half_steps / 2 + 1], after_wait = [2, 3, 5 * half_steps / 2 + 1]),
)]
pub fn rx(half_steps: u8) {
    assert!(
        (2..=12).contains(&half_steps),
        "mil1553::rx: 2 to 12 steps per half bit"
    );
    'hunt: loop {
        // A sync from an idle bus: positive for 1.5 bits. No data bit stays
        // positive for more than one bit.
        wait(pin(0) == 1);
        nop().delay(half_steps * 5 / 2 - 1);
        if jmp_pin() {
            wait(pin(0) == 0); // the middle of the sync
            x = 1;
            'word: loop {
                // The second half of the sync, three half bits.
                set(pins, 0);
                isr = null;
                shift_in(x, 1);
                set(pins, 0);
                crc = null;
                set(pins, 0);
                y = 16;
                for _ in 0..=y {
                    shift_in(pins, 1);
                }
                x = crc; // OSR shifts right: the CRC is bit-reversed, the parity in bit 0
                shift_in(x, 1);
                push();
                // The next word of the message starts now, or the bus is
                // idle: look at both lines.
                osr = pins;
                shift_out(y, 1);
                shift_out(x, 1);
                if x != 0 {
                    // A data sync: wait for its middle.
                    wait(pin(0) == 1);
                    x = 0;
                    continue 'word;
                }
                if y == 0 {
                    continue 'hunt;
                }
                wait(pin(0) == 0);
                x = 1;
            }
        }
    }
}

/// A FIFO word for [`tx`]: a command or status word (`command`), or a
/// data word.
pub fn word(command: bool, data: u16) -> u32 {
    u32::from(command) << 31 | u32::from(data) << 15
}

/// A word as [`rx`] returns it: sync type, data, parity right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Word {
    pub command: bool,
    pub data: u16,
    pub parity_ok: bool,
}

/// Decodes a FIFO word of [`rx`].
pub fn decode(raw: u32) -> Word {
    Word {
        command: raw >> 18 & 1 == 1,
        data: !(raw >> 2) as u16,
        parity_ok: raw & 1 == 0,
    }
}

/// A command word: remote terminal address (0 to 31), transmit (`true`:
/// the terminal sends) or receive, subaddress (0 to 31), word count (1 to
/// 32, 32 coded as 0).
pub fn command(terminal: u8, transmit: bool, subaddress: u8, count: u8) -> u16 {
    assert!(
        terminal < 32 && subaddress < 32 && (1..=32).contains(&count),
        "mil1553::command: field out of range"
    );
    u16::from(terminal) << 11
        | u16::from(transmit) << 10
        | u16::from(subaddress) << 5
        | u16::from(count % 32)
}
