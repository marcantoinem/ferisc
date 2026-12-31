//! Clock outputs: a square wave for a peripheral that needs a clock, and
//! bursts of pulses.

use crate::prelude::*;

/// A square wave on the side-set pin: `high_steps` steps high and `low_steps`
/// low (1 to 16 each). The fractional divider gives any frequency up to 30 MHz
/// on average: an audio codec's 12.288 MHz MCLK is 1 step high and 1 low at
/// `CLKDIV` 0x00710001 (jitter of one 60 MHz clock).
#[program(side_set = 1, timing(steps = [high_steps, low_steps]))]
pub fn square(high_steps: u8, low_steps: u8) {
    assert!(
        (1..=16).contains(&high_steps) && (1..=16).contains(&low_steps),
        "clock::square: phases of 1 to 16 steps"
    );
    loop {
        nop().side(1).delay(high_steps - 1);
        nop().side(0).delay(low_steps - 1);
    }
}

/// Bursts of pulses on the side-set pin: for each word `n` the host queues,
/// `n + 1` pulses of `high_steps` high then `low_steps` low (2 to 16 each),
/// then one word back (any value) to say the burst is over. For stepper motor
/// drivers (DIR on another GPIO), pulse counters, chip test clocks.
#[program(side_set = 1, timing(steps = [2, high_steps, low_steps, low_steps + 3]))]
pub fn burst(high_steps: u8, low_steps: u8) {
    assert!(
        (2..=16).contains(&high_steps) && (2..=16).contains(&low_steps),
        "clock::burst: phases of 2 to 16 steps"
    );
    loop {
        pull().side(0);
        #[side(0)]
        x = osr;
        #[side(0)]
        for _ in 0..=x {
            nop().side(1).delay(high_steps - 1);
            nop().side(0).delay(low_steps - 2);
        }
        push().side(0);
    }
}
