//! Classical CAN node, base frames: a transmitter and a receiver that
//! acknowledges, on two state machines.
//!
//! Both use the line coder: stuffing after 5 equal levels, CRC-15
//! (polynomial `0x4599 << 1`), 10 steps per bit. The bit rate is the step
//! rate divided by 10: `CLKDIV` 5 gives 1 Mbit/s at 60 MHz.

use crate::prelude::*;

/// Transmitter: OUT and SET are the TX pin, IN is the RX pin.
///
/// The host queues the number of bits from start of frame to the end of the data
/// field, minus one, then those bits, first bit at the top of each word. The
/// coder adds the stuff bits and the CRC. One word comes back per frame: 0
/// when a receiver acknowledged it, 1 otherwise. It does not arbitrate. The
/// CRC needs no seed: sending it through the coder leaves the register at
/// zero.
#[program(
    out_count = 1,
    set_count = 1,
    shift(autopull, out_right = false, in_right = false),
    coder(tx, stuff_len = 5, bit_steps = 10, crc_poly = 0x4599 << 1),
    timing(steps = [1, 2, 4, 6, 64, 65]),
)]
pub fn tx() {
    loop {
        // ACK delimiter, end of frame and intermission, with the delays here
        // and at the end.
        set(pins, 1).delay(31);
        shift_out(x, 32).delay(31);
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        osr = crc;
        x = 14;
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        set(pins, 1); // CRC delimiter, after a stuff bit that is still due
        set(pins, 1).delay(5); // ACK slot: recessive, then to its middle
        shift_in(pins, 1);
        push().delay(31);
        shift_out(null, 32).delay(31); // drop the rest of the CRC word
    }
}

/// Receiver: IN is the RX pin, OUT and SET are the TX pin, used for the
/// acknowledge only.
///
/// It returns every bit from start of frame to the end of the CRC, destuffed,
/// and drives the ACK slot dominant when the CRC matches. On a CRC error it
/// raises IRQ flag `crc_error_irq` instead and lets the ACK slot pass. Remote
/// frames and data lengths above 8 are not handled.
#[program(
    out_count = 1,
    set_count = 1,
    shift(autopush, in_right = false),
    coder(rx, stuff_len = 5, bit_steps = 10, crc_poly = 0x4599 << 1),
    timing(steps = [2, 4, 5, 6, 9, 37], after_wait = [6]),
)]
pub fn rx(crc_error_irq: u8) {
    loop {
        set(pins, 1); // recessive; the coder starts from an idle bus
        crc = null;
        wait(pin(0) == 0).delay(4); // start of frame, then to the sample point
        x = 18; // SOF, identifier, RTR, IDE, r0, DLC
        for _ in 0..=x {
            shift_in(pins, 1);
        }
        osr = isr;
        shift_out(y, 4); // DLC
        // Data field and CRC: 15 + 8 × DLC bits, counted as 15 bits, then 8
        // more per data byte.
        x = 14;
        for _ in 0..=y {
            for _ in 0..=x {
                shift_in(pins, 1);
            }
            x = 7;
        }
        set(pins, 1); // in the CRC delimiter, after a last stuff bit
        push();
        x = crc;
        if (x == 0).delay(1) {
            // Remainder zero: dominant for the ACK slot.
            #[delay(8)]
            pins = null;
        } else {
            irq_set(crc_error_irq).delay(30); // 32 steps with the jump back
        }
    }
}
