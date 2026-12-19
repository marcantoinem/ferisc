//! Stepper motor drivers with a STEP and DIR interface (A4988, DRV8825,
//! TMC2208 and the like): each rising edge of STEP moves the motor one
//! (micro)step in the direction DIR gives.

use crate::prelude::*;

/// Moves: side-set STEP, OUT pin DIR. Each word is a segment: DIR in bit
/// 0, the number of steps minus one in bits 1 to 15, and the period in
/// bits 16 to 31: STEP is high `high_steps` steps (1 to 16) and low
/// `period + 3` steps, so the host ramps the speed with segments of
/// decreasing periods ([`segment`]). Loading a segment takes 3 steps: the
/// last step of a segment stays low 3 steps longer. DIR changes as a
/// segment starts,
/// with STEP low; drivers want it settled about 200 ns before the next
/// rising edge, which the low time covers.
#[program(side_set = 1, out_count = 1, shift(out_right = true), timing(steps = [1, 2, 3, 4, high_steps], data_dependent))]
pub fn steps(high_steps: u8) {
    assert!((1..=16).contains(&high_steps), "stepper::steps: STEP high 1 to 16 steps");
    loop {
        pull().side(0);
        shift_out(pins, 1).side(0);
        shift_out(x, 15).side(0);
        #[side(0)]
        for _ in 0..=x {
            #[side(1)]
            #[delay(high_steps - 1)]
            y = osr;
            #[side(0)]
            while dec(y) {}
        }
    }
}

/// A [`steps`] segment of `count` steps (1 to 32,768), forward (DIR high)
/// or back, with STEP low `low_steps` steps (3 to 65,538) between steps.
pub fn segment(forward: bool, count: u32, low_steps: u32) -> u32 {
    assert!((1..=1 << 15).contains(&count), "stepper::segment: 1 to 32,768 steps");
    assert!((3..=65_538).contains(&low_steps), "stepper::segment: 3 to 65,538 steps low");
    u32::from(forward) | (count - 1) << 1 | (low_steps - 3) << 16
}
