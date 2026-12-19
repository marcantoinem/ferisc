//! SSI (synchronous serial interface): absolute rotary and linear encoders
//! (and BiSS-C devices in SSI mode). The controller clocks the position
//! out of the encoder: the first falling edge of CLK latches it, then each
//! rising edge puts out the next bit, most significant first, often in
//! Gray code. After the last bit the encoder holds DATA low for its
//! monoflop time (about 20 us), then releases it high.

use crate::prelude::*;

/// Controller: side-set is CLK (idle high, through an RS-422 driver), the
/// IN pin is DATA. For each word the host queues (any value), `bits` clock
/// periods (1 to 32) of `half_steps` steps high and low (2 to 16), then
/// one word with the position at the bottom ([`gray_to_binary`] if the
/// encoder sends Gray code). The bits are read as CLK falls, half a period
/// after the encoder put them out. The host waits out the monoflop time
/// between reads, or checks the DATA level it reads back by asking one bit
/// more than the position (a 0 after the position).
#[program(side_set = 1, shift(in_right = false), timing(steps = [2, 3, half_steps]))]
pub fn read(bits: u8, half_steps: u8) {
    assert!((1..=32).contains(&bits), "ssi::read: 1 to 32 bits");
    assert!((2..=16).contains(&half_steps), "ssi::read: half periods of 2 to 16 steps");
    let h = half_steps;
    loop {
        pull().side(1);
        #[side(1)]
        x = bits - 1;
        // The first falling edge latches the position.
        nop().side(0).delay(h - 1);
        #[side(0)]
        for _ in 0..=x {
            nop().side(1).delay(h - 1);
            shift_in(pins, 1).side(0).delay(h - 2);
        }
        push().side(1);
    }
}

/// Gray code to binary.
pub const fn gray_to_binary(gray: u32) -> u32 {
    let mut b = gray;
    let mut shift = 1;
    while shift < 32 {
        b ^= b >> shift;
        shift <<= 1;
    }
    b
}

/// Binary to Gray code (for tests and encoder models).
pub const fn binary_to_gray(b: u32) -> u32 {
    b ^ b >> 1
}
