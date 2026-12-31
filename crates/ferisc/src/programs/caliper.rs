//! The data port of cheap digital calipers and dial indicators: a clock and a
//! data line, 24 bits a reading, least significant first, taken as the clock
//! rises. 16 bits of value in hundredths of a millimetre (or two-thousandths of
//! an inch), then 8 flag bits (bit 4 the sign, bit 7 inches). [`tx`] plays the
//! caliper.

use crate::prelude::*;

/// Sends one reading per word ([`reading`]): the side-set pin is the clock, low
/// for `low_steps` and high for `high_steps` a bit (1 to 16 each) and high
/// between readings; the OUT pin is the data, changing while the clock is low.
#[program(side_set = 1, out_count = 1, shift(out_right = true, pull_threshold = 24), timing(steps = [2, high_steps, high_steps + 2, low_steps]))]
pub fn tx(low_steps: u8, high_steps: u8) {
    assert!((1..=16).contains(&low_steps) && (1..=16).contains(&high_steps), "caliper::tx: phases of 1 to 16 steps");
    loop {
        pull().side(1);
        #[side(1)]
        x = 23;
        #[side(1)]
        #[delay(high_steps - 1)]
        for _ in 0..=x {
            shift_out(pins, 1).side(0).delay(low_steps - 1);
        }
    }
}

/// The word for [`tx`]: `value` in hundredths of a millimetre, or in
/// two-thousandths of an inch with `inch`.
pub fn reading(value: i32, inch: bool) -> u32 {
    assert!(value.unsigned_abs() < 1 << 16, "caliper::reading: 16-bit magnitude");
    value.unsigned_abs() | u32::from(value < 0) << 20 | u32::from(inch) << 23
}
