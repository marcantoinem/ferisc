//! HX711 24-bit load cell (weighing scale) ADC: a clock in, data out, no
//! chip select. DOUT goes low when a conversion is ready; each clock pulse
//! shifts out a bit, most significant first, and 1 to 3 more pulses
//! choose the channel and gain of the next conversion.

use crate::prelude::*;

/// Pulses per reading, by the next conversion's input.
pub const CHANNEL_A_128: u8 = 25;
pub const CHANNEL_B_32: u8 = 26;
pub const CHANNEL_A_64: u8 = 27;

/// Reader: PD_SCK is the side-set pin, DOUT the IN pin. It waits for DOUT
/// low, clocks the 24 bits in with `pulses` pulses (25 to 27, see the
/// constants), each high for `high_steps` and low for `low_steps + 1`
/// steps (1 to 16; DOUT is read at the end of the high phase, which must
/// last 3 system clocks or more) and pushes the reading at the bottom of
/// a word ([`value`]). PD_SCK high for over 60 us powers the chip down,
/// so the pulses must be short: `(2, 2)` at `CLKDIV` 29 is 1 us high.
/// The chip converts at 10 or 80 samples per second.
#[program(side_set = 1, shift(in_right = false), timing(steps = [2, high_steps, low_steps, low_steps + 1], after_wait = [2]))]
pub fn read(pulses: u8, high_steps: u8, low_steps: u8) {
    assert!((25..=27).contains(&pulses), "hx711::read: 25 to 27 pulses");
    assert!(
        (1..=16).contains(&high_steps) && (1..=16).contains(&low_steps),
        "hx711::read: phases of 1 to 16 steps"
    );
    loop {
        wait(pin(0) == 0).side(0);
        #[side(0)]
        x = 23;
        #[side(0)]
        for _ in 0..=x {
            nop().side(1).delay(high_steps - 1);
            shift_in(pins, 1).side(0).delay(low_steps - 1);
        }
        for _ in 24..pulses {
            nop().side(1).delay(high_steps - 1);
            nop().side(0).delay(low_steps - 1);
        }
        push().side(0);
    }
}

/// The signed reading in a word from [`read`].
pub const fn value(word: u32) -> i32 {
    ((word << 8) as i32) >> 8
}
