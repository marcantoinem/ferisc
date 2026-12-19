//! Renesas AUD (Advanced User Debugger) trace port, the branch trace of
//! SuperH and H8S parts: AUDCK, AUDSYNC and the nibble bus AUDATA[3:0].
//! Each message is a command nibble, sent with AUDSYNC high, that gives
//! the length of the address that follows (8: 1 nibble, 9: 2, 10: 4, 11:
//! 8), then the address nibbles, least significant first, with AUDSYNC
//! low; the trace tool reads on AUDCK's rising edge. (AUDSYNC as sigrok's
//! `aud` decoder reads it: high on the command nibble.)

use crate::prelude::*;

/// Trace output: side-set AUDCK, OUT pins AUDATA0 to AUDATA3, SET pin
/// AUDSYNC. One message per word, the low `nibbles` nibbles of the word
/// (1, 2, 4 or 8: the branch target's address, or its low part); AUDCK
/// low then high for `half_steps` steps each (4 to 16). After each
/// message, one AUDCK cycle with AUDSYNC high and AUDATA 0 (no message)
/// ends it, so the tool sees it before the next.
#[program(side_set = 1, out_count = 4, set_count = 1, shift(out_right = true), timing(steps = [1, 2, half_steps - 3, half_steps - 2, half_steps - 1, half_steps]))]
pub fn trace(nibbles: u8, half_steps: u8) {
    assert!(matches!(nibbles, 1 | 2 | 4 | 8), "aud::trace: 1, 2, 4 or 8 nibbles");
    assert!((4..=16).contains(&half_steps), "aud::trace: half periods of 4 to 16 steps");
    let h = half_steps;
    let command = 8 + nibbles.trailing_zeros() as u8;
    loop {
        pull().side(0);
        set(pins, 1).side(0);
        #[side(0)]
        x = command;
        #[side(0)]
        #[delay(h - 4)]
        pins = x;
        nop().side(1).delay(h - 3);
        set(pins, 0).side(1);
        #[side(1)]
        x = nibbles - 1;
        #[side(1)]
        #[delay(h - 1)]
        for _ in 0..=x {
            shift_out(pins, 4).side(0).delay(h - 1);
        }
        // No message: AUDSYNC high, AUDATA 0.
        set(pins, 1).side(0);
        #[side(0)]
        #[delay(h - 2)]
        pins = null;
        nop().side(1).delay(h - 1);
    }
}
