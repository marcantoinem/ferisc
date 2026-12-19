//! PJDL (Padded Jittering Data Link, v4.1), the single-wire link of PJON:
//! the line idles low; every byte is a pad bit (high, longer than a data
//! bit) and a low sync bit, then 8 data bits, least significant first
//! (high for 1). A frame starts with an initializer of three pads and their
//! sync bits; a receiver resynchronises on every pad, so no clock is shared.

use crate::prelude::*;

/// Mode 1 timing: data bits of 44 us, pads of 116 us (11 and 29 steps of
/// 4 us).
pub const MODE_1_STEP_US: u32 = 4;

/// Transmitter: one symbol per word ([`frame`]): a byte (`byte << 1 | 1`)
/// or a bare pad and sync bit (`0`, three make an initializer). Data bits
/// take 11 steps and pads 29 (mode 1 at 4 us a step); the SET and OUT pin
/// is the line, low while nothing is queued.
#[program(set_count = 1, out_count = 1, shift(out_right = true, pull_threshold = 32), timing(steps = [2, 11, 29]))]
pub fn tx() {
    // X is what an empty FIFO gives `pull noblock`: never a symbol.
    x = !null;
    loop {
        pull();
        while {
            // The pad: 29 steps high (28 + the flag read).
            set(pins, 1).delay(27);
            shift_out(y, 1);
            // The sync bit: 11 steps low, with the jump and the wait.
            set(pins, 0).delay(6);
            if y != 0 {
                nop().delay(2);
                shift_out(pins, 1).delay(10);
                shift_out(pins, 1).delay(10);
                shift_out(pins, 1).delay(10);
                shift_out(pins, 1).delay(10);
                shift_out(pins, 1).delay(10);
                shift_out(pins, 1).delay(10);
                shift_out(pins, 1).delay(10);
                // The last bit ends with the 3 steps below.
                shift_out(pins, 1).delay(7);
            }
            // The next symbol, if one is queued, starts at once.
            pull().noblock();
            y = osr;
            x != y
        } {}
        // End of the frame: the line rests low.
        set(pins, 0);
    }
}

/// The words of a frame for [`tx`]: the initializer, then `bytes`.
pub fn frame(bytes: &[u8]) -> Vec<u32> {
    let mut words = vec![0, 0, 0];
    words.extend(bytes.iter().map(|&b| u32::from(b) << 1 | 1));
    words
}
