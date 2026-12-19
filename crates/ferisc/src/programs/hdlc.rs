//! HDLC framing: flag, bit-stuffed payload, CRC-16/X-25, flag.

use crate::prelude::*;

/// Transmitter, 4 steps per bit, with stuffing after five ones and the
/// CRC-16 (polynomial 0x1021) in the line coder.
///
/// OUT and SET are the data pin, which idles high. The host queues
/// the number of payload bits, minus one, then the payload, first bit at the
/// bottom of each word; the first payload word must be queued before the
/// opening flag ends.
#[program(
    out_count = 1,
    set_count = 1,
    shift(autopull),
    coder(tx, stuff_ones, stuff_len = 5, bit_steps = 4, crc_poly = 0x1021)
, timing(steps = [1, 2, 3, 4, 24]))]
pub fn tx() {
    loop {
        shift_out(x, 32);
        // Opening flag: 0, six ones, 0.
        set(pins, 0);
        set(pins, 1).delay(23);
        set(pins, 0);
        crc = !null;
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        osr = !crc;
        x = 15;
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        // Closing flag, after a stuff bit that is still due.
        set(pins, 0);
        set(pins, 1).delay(23);
        set(pins, 0);
        set(pins, 1); // idle
        shift_out(null, 32); // drop the rest of the CRC word
    }
}
