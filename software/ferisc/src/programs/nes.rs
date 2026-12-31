//! NES and SNES gamepads (a 4021 shift register, 8 or 16 buttons) and
//! clones: LATCH loads the buttons, each CLOCK rising edge shifts the next
//! one out on DATA, active low.

use crate::prelude::*;

/// Reads a pad for each word the host queues (any value): side-set bit 0
/// is CLOCK (idles high), bit 1 LATCH, the IN pin DATA. A 2-half-bit
/// LATCH pulse, then `bits` bits (8 for the NES, 16 for the SNES), CLOCK
/// low and high `half_steps` each (2 to 8; 6 us on a console: `CLKDIV`
/// 59 and 6 steps). DATA is read as CLOCK falls, a half bit after the edge
/// that shifted it. The bits come back at the bottom of a word, the first
/// one at the top: [`buttons`].
#[program(side_set = 2, shift(in_right = false), timing(steps = [1, half_steps, half_steps + 2, 2 * half_steps]))]
pub fn read(bits: u8, half_steps: u8) {
    assert!((1..=32).contains(&bits) && (2..=8).contains(&half_steps), "nes::read: 1 to 32 bits, half bits of 2 to 8 steps");
    let h = half_steps;
    loop {
        pull().side(1);
        nop().side(3).delay(h - 1);
        nop().side(3).delay(h - 1);
        #[side(1)]
        #[delay(h - 1)]
        x = bits - 1;
        #[side(1)]
        for _ in 0..=x {
            shift_in(pins, 1).side(0).delay(h - 1);
            nop().side(1).delay(h - 2);
        }
        push().side(1);
    }
}

/// The buttons of a [`read`] word of `bits` bits: bit `n` set when the
/// `n`th button shifted out is pressed (NES: A, B, Select, Start, Up,
/// Down, Left, Right; SNES: B, Y, Select, Start, Up, Down, Left, Right, A,
/// X, L, R, then four 1s).
pub fn buttons(word: u32, bits: u8) -> u32 {
    (0..bits).fold(0, |b, n| b | u32::from(word >> (bits - 1 - n) & 1 == 0) << n)
}
