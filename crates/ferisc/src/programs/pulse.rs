//! Pulse width measurement, and the HC-SR04 ultrasonic ranger built on it.

use crate::prelude::*;

/// Measures every high pulse on the IN pin, which must also be the
/// `jmp_pin`: one word per pulse, its width in units of 2 steps (the
/// first unit is counted when the pulse is seen, so a word `n` is a width
/// between `2n - 1` and `2n + 2` steps, input synchroniser included).
/// Pulses up to 2^32 units; the low time between pulses is not measured.
#[program]
pub fn high_width() {
    loop {
        wait(pin(0) == 0);
        wait(pin(0) == 1);
        x = !null;
        for _ in 0..=x {
            if !jmp_pin() {
                break;
            }
        }
        isr = !x;
        push();
    }
}

/// HC-SR04 and compatible ultrasonic rangers: for each word the host
/// queues (any value), a trigger pulse of `trigger_steps` steps (1 to 32;
/// at least 10 us) on the SET pin, then the width of the echo pulse on the
/// IN pin, which must also be the `jmp_pin`, in units of 2 steps as with
/// [`high_width`]. With 1 us steps (`CLKDIV` 59 at 60 MHz) a unit is 2 us,
/// and the distance is about `n * 2 / 58` cm. The sensor times out on its
/// own after about 38 ms with no echo.
#[program(set_count = 1)]
pub fn ranger(trigger_steps: u8) {
    assert!((1..=32).contains(&trigger_steps), "pulse::ranger: trigger of 1 to 32 steps");
    loop {
        pull();
        set(pins, 1).delay(trigger_steps - 1);
        set(pins, 0);
        wait(pin(0) == 1);
        x = !null;
        for _ in 0..=x {
            if !jmp_pin() {
                break;
            }
        }
        isr = !x;
        push();
    }
}
