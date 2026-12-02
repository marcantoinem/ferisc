//! USB low-speed: data packets with NRZI and bit stuffing on a differential
//! pair.

use crate::program;

/// Data packet transmitter: SYNC, PID, payload, CRC-16 and end of packet.
///
/// `CODECTRL`: `tx_code`, NRZI, stuffing after runs of ones, stuff length 6,
/// CRC polynomial 0x8005; 1.5 Mbit/s is 40 clocks per bit at 60 MHz, for
/// example 10 steps per bit with `CLKDIV` 3. `SHIFTCTRL`: OSR shifts right with
/// autopull. The first OUT/SET pin is D-, the second is D+. The host queues
/// the number of payload bits, minus one, then SYNC (0x80), the PID and the
/// payload, first bit at the bottom of each word. The payload cannot be
/// empty.
#[program]
pub fn tx() {
    loop {
        out(x, 32);
        y = 15;
        for _ in 0..=y {
            out(pins, 1); // SYNC and PID, outside the CRC
        }
        crc = !null;
        for _ in 0..=x {
            out(pins, 1);
        }
        osr = !crc;
        y = 15;
        for _ in 0..=y {
            out(pins, 1);
        }
        // SE0 for two bits, after a stuff bit that is still due, then J.
        set(pins, 0);
        set(pins, 0);
        set(pins, 1);
        out(null, 32); // drop the rest of the CRC word
    }
}
