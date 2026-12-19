//! Pulse width measurement, and the HC-SR04 ultrasonic ranger built on it.

use crate::prelude::*;

/// Measures every high pulse on the IN pin, which must also be the
/// `jmp_pin`: one word per pulse, its width in units of 2 steps (the
/// first unit is counted when the pulse is seen, so a word `n` is a width
/// between `2n - 1` and `2n + 2` steps, input synchroniser included).
/// Pulses up to 2^32 units; the low time between pulses is not measured.
#[program(timing(steps = [2], after_wait = [2]))]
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
#[program(set_count = 1, timing(steps = [2, 5, trigger_steps], after_wait = [2]))]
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

/// Times every level of the IN pin, which must also be the `jmp_pin`: one
/// word per run of equal levels, low and high in turn from a low run, its
/// length in units of 2 steps. A low run of `n` units lasts `2n + 4` to
/// `2n + 6` steps and a high run `2n + 3` to `2n + 5` (the program spends
/// a few steps between runs, and sees each level every other step). The
/// program starts with a low run: on a high line its first word is 0, and
/// the second the rest of that high run. A logic analyser for slow
/// signals, and the receiver of any infrared protocol behind a
/// demodulating receiver (RC5, SIRC, ...): the host decodes the widths.
#[program(timing(steps = [2, 4, 5]))]
pub fn levels() {
    loop {
        x = !null;
        for _ in 0..=x {
            if jmp_pin() {
                break;
            }
        }
        isr = !x;
        push();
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

/// Frequency counter: the period of the signal on the IN pin, which must
/// also be the `jmp_pin`, from rising edge to rising edge, one word per
/// period in units of 2 steps: a word `n` is a period of `2n + 6` steps,
/// give or take one (the program sees the pin every other step). The first word starts at the
/// first rising edge after a low level.
#[program(timing(steps = [2, 4, 5]))]
pub fn period() {
    wait(pin(0) == 0);
    // As long as the steps between periods in the loop.
    wait(pin(0) == 1).delay(2);
    loop {
        x = !null;
        for _ in 0..=x {
            if !jmp_pin() {
                break;
            }
        }
        for _ in 0..=x {
            if jmp_pin() {
                break;
            }
        }
        isr = !x;
        push();
    }
}

/// The runs of [`levels`]' words as (level, steps), low first, each the
/// middle of its range (a low run of `n` units is `2n + 5` steps, a high
/// run `2n + 4`).
pub fn runs(words: &[u32]) -> Vec<(bool, u32)> {
    words
        .iter()
        .enumerate()
        .map(|(i, &n)| {
            let high = i % 2 == 1;
            (high, 2 * n + if high { 4 } else { 5 })
        })
        .collect()
}
