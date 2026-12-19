//! PWM: a pulse train whose high time the host sets, for LEDs, motors
//! (through a driver) and RC servos.

use crate::prelude::*;

/// Output on the SET pin. The first word the host queues is the period
/// `p`, every later one a level `l`; the program keeps the last level
/// until the host queues another, so the host writes only on a change.
///
/// A period is `4 * p + 8` steps, of which `4 * l + 6` are high for
/// `l <= p` (never high above `p`). So the level runs from 6 steps high to
/// all but 2 steps high, in steps of 4. An RC servo at 50 Hz: steps of
/// 1 us (`CLKDIV` 59 at 60 MHz), `p` 4998 (20 ms), `l` 248 to 498 for
/// about 1 to 2 ms.
#[program(set_count = 1, timing(steps = [2, 4, 6, 8], data_dependent))]
pub fn out() {
    pull();
    isr = osr;
    loop {
        pull().noblock();
        x = osr;
        y = isr;
        set(pins, 0);
        // Four steps per count: high from the count where Y reaches X.
        for _ in 0..=y {
            if x != y {
                nop().delay(1);
            } else {
                set(pins, 1);
            }
        }
    }
}

/// Period word for [`out`] from its length in steps (at least 8, rounded
/// down to `4 * p + 8`).
pub const fn period(steps: u32) -> u32 {
    (steps - 8) / 4
}

/// Level word for [`out`] from the high time in steps (at least 6, rounded
/// down to `4 * l + 6`).
pub const fn level(steps: u32) -> u32 {
    (steps - 6) / 4
}
