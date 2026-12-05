//! NEC infrared remote control protocol, as received by a demodulating IR
//! receiver (TSOP38238 and the like), whose output is low during a burst.

use crate::prelude::*;

/// Receiver: IN is the receiver's output and `jmp_pin` too. A step is an
/// eighth of the 562.5 us unit of the protocol: `CLKDIV` 4218 at 60 MHz
/// (70.3 us).
///
/// A frame is a 9 ms burst, 4.5 ms space, then 32 bits, each a 562.5 us
/// burst and a 562.5 us (0) or 1687.5 us (1) space, least significant bit
/// first. The program checks the leader, samples each space 844 us after it
/// starts, and returns the 32 bits as one word: address, inverted address
/// (or the high byte of an extended address), command, inverted command,
/// from bit 0. A repeat code (9 ms burst, 2.25 ms space) returns
/// [`REPEAT`], which no frame can give, its command byte and inverse
/// disagreeing.
#[program(shift(in_right = true))]
pub fn rx() {
    loop {
        wait(pin(0) == 0);
        nop().delay(31);
        nop().delay(31); // 4.5 ms into the burst
        if jmp_pin() {
            continue; // already over: not a leader
        }
        wait(pin(0) == 1).delay(31);
        nop().delay(3); // 2.5 ms into the space
        if !jmp_pin() {
            isr = !null; // the burst after a 2.25 ms space: repeat code
        } else {
            x = 31;
            wait(pin(0) == 0); // the first bit's burst
            'bits: loop {
                // 844 us into the space: still a space for a 1, the middle
                // of the next burst for a 0.
                wait(pin(0) == 1).delay(11);
                shift_in(pins, 1);
                if jmp_pin() {
                    wait(pin(0) == 0); // a 1: on to the next burst
                } else if dec(x) {
                    // A 0: back in time for the end of this burst.
                    continue 'bits;
                } else {
                    break 'bits;
                }
                if dec(x) {
                    continue 'bits;
                }
                break 'bits;
            }
        }
        push();
    }
}

/// What [`rx`] returns for a repeat code.
pub const REPEAT: u32 = u32::MAX;
