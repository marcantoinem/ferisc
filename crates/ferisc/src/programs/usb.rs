//! USB low-speed: data packets with NRZI and bit stuffing on a differential
//! pair.

use crate::prelude::*;

/// Data packet transmitter: SYNC, PID, payload, CRC-16 and end of packet,
/// `bit_steps` steps per bit (1 to 32). The line coder does NRZI, stuffing
/// after six ones and the CRC-16 (polynomial 0x8005). 1.5 Mbit/s is 40
/// clocks per bit at 60 MHz: for example 10 steps per bit with `CLKDIV` 3.
///
/// The first OUT/SET pin is D-, the second is D+. The host queues
/// the number of payload bits, minus one, then SYNC (0x80), the PID and the
/// payload, first bit at the bottom of each word. The payload cannot be
/// empty.
#[program(
    out_count = 2,
    set_count = 2,
    shift(autopull),
    coder(tx, nrzi, stuff_ones, stuff_len = 6, bit_steps = bit_steps, crc_poly = 0x8005),
)]
pub fn tx(bit_steps: u8) {
    loop {
        shift_out(x, 32);
        y = 15;
        for _ in 0..=y {
            shift_out(pins, 1); // SYNC and PID, outside the CRC
        }
        crc = !null;
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        osr = !crc;
        y = 15;
        for _ in 0..=y {
            shift_out(pins, 1);
        }
        // SE0 for two bits, after a stuff bit that is still due, then J.
        set(pins, 0);
        set(pins, 0);
        set(pins, 1);
        shift_out(null, 32); // drop the rest of the CRC word
    }
}
