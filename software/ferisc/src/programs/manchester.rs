//! Manchester (bi-phase level) coding of a continuous bit stream, as in RFID
//! tags, 10BASE-T and many radio modules: every bit has a transition in its
//! middle. A 1 is low then high (IEEE 802.3); for the G. E. Thomas convention,
//! invert the words.

use crate::prelude::*;

/// Transmitter: the OUT pin, a half bit of `half_steps` steps (2 to 32).
/// 32 bits per word, most significant first. When the FIFO runs dry the
/// line holds the second half of the last bit.
#[program(out_count = 1, shift(autopull, out_right = false, pull_threshold = 32), timing(steps = [half_steps]))]
pub fn tx(half_steps: u8) {
    assert!((2..=32).contains(&half_steps), "manchester::tx: half bits of 2 to 32 steps");
    let h = half_steps;
    loop {
        shift_out(y, 1);
        #[delay(h - 1)]
        pins = !y;
        #[delay(h - 2)]
        pins = y;
    }
}

/// Receiver with clock recovery: the IN pin, also the `jmp_pin`. A half bit is
/// `half_steps` steps (even, 4 to 20). The program resynchronises on the
/// transition in the middle of each bit, so the sender's rate may be off by
/// several percent. It locks onto the stream at the first two bits that differ;
/// the host finds the frames with a preamble and a sync word in the words (32
/// bits each, first received at the top).
#[program(shift(autopush, in_right = false, push_threshold = 32), timing(steps = [1, 2, 3 * half_steps / 2 - 1], after_wait = [1, 2]))]
pub fn rx(half_steps: u8) {
    assert!(
        half_steps.is_multiple_of(2) && (4..=20).contains(&half_steps),
        "manchester::rx: half bits of 4 to 20 steps, even"
    );
    let wait = 3 * half_steps / 2 - 2;
    loop {
        if jmp_pin() {
            wait(pin(0) == 0);
        } else {
            wait(pin(0) == 1);
        }
        shift_in(pins, 1).delay(wait);
    }
}
