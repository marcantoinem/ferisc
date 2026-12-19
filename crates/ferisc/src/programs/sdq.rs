//! TI SDQ, the single-wire bus of battery gauges and authentication chips
//! (also used by Apple accessories): the host side's writes. Each bit is a
//! low pulse followed by the line released, short for a 1 and long for a
//! 0, least significant bit first; a low longer than a bit is a break,
//! which resets the slaves before a command.

use crate::prelude::*;

/// Sends bytes: one byte per word, least significant bit first, each bit
/// `bit_steps` steps (12 to 32, a multiple of 4): low for a quarter of it
/// for a 1, three quarters for a 0, then high. The SET and OUT pin is the
/// line (drive it open drain through an external transistor, or let the
/// chip drive it on a point-to-point link). The line rests high while the
/// FIFO is empty. [`break_instructions`] send a break through `EXEC`.
#[program(set_count = 1, out_count = 1, shift(out_right = true, pull_threshold = 8), timing(steps = [bit_steps / 2, bit_steps / 4]))]
pub fn tx(bit_steps: u8) {
    assert!((12..=32).contains(&bit_steps) && bit_steps % 4 == 0, "sdq::tx: 12 to 32 steps a bit, a multiple of 4");
    let q = bit_steps / 4;
    loop {
        // Waits here with the line high when there is nothing to send.
        pull().if_empty();
        set(pins, 0).delay(q - 1);
        // A 1 releases the line after a quarter, a 0 after three.
        shift_out(pins, 1).delay(2 * q - 1);
        set(pins, 1).delay(q - 2);
    }
}

/// A break for [`tx`], through `EXEC` while the line rests: these
/// instructions in turn hold the line low for 32 steps, then release it.
pub fn break_instructions() -> [u16; 2] {
    [crate::instr!(set(pins, 0).delay(31)), crate::instr!(set(pins, 1).delay(7))]
}
