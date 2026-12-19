//! Analog measurements with a few passive parts: a sigma-delta ADC from a
//! comparator (or a Schmitt input) and an RC, capacitive touch keys, and a
//! key matrix scanner.

use crate::prelude::*;

/// Sigma-delta ADC: a capacitor is charged from the input voltage and from
/// the OUT pin through two equal resistors; the IN pin is a comparator
/// (or a Schmitt input) telling whether the capacitor is above half the
/// supply. Each step the OUT pin is driven to the opposite of the
/// comparator, which holds the capacitor at the threshold, and the
/// comparator is sampled: the density of ones is the input voltage over
/// the supply. 32 samples per word (3 steps each), the host counts them
/// (and filters the sums for more bits).
#[program(out_count = 1, shift(autopush, in_right = false, push_threshold = 32), timing(steps = [1, 2]))]
pub fn sigma_delta() {
    loop {
        y = pins;
        shift_in(y, 1);
        pins = !y;
    }
}

/// Capacitive touch key: the SET pin (GPIO 0 to 7, also the `jmp_pin`) is
/// the electrode, with a resistor of about 1 MOhm to ground. For each word
/// the host queues (any value) the program charges it for 32 steps, lets it
/// go and times its discharge: one word, the time it stayed high in units
/// of 2 steps. A finger adds capacitance: the time grows by tens of
/// percent. Steps of 0.1 to 1 us suit tens of pF.
#[program(set_count = 1, timing(steps = [2, 5, 32]))]
pub fn touch() {
    set(pins, 1);
    loop {
        pull();
        set(pindirs, 1).delay(31);
        set(pindirs, 0);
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

/// Key matrix scanner: `rows` rows (1 to 5) on the SET pins (GPIO 0 to 7,
/// driven low one at a time, open drain), `cols` columns (rows * cols up
/// to 32) on IN pins with pull-ups. For each word the host queues (any
/// value), one scan: one word with a bit per key, 0 when pressed: row 0
/// in the highest of the `rows * cols` low bits' groups, column 0 the low
/// bit of each group ([`pressed`]). Each row
/// settles `settle` steps (1 to 32) before its columns are read: more
/// than 2 system clocks (input synchroniser) plus the wiring's RC. Diodes in
/// series with the keys avoid ghost keys when several are pressed.
#[program(set_count = rows, shift(in_right = false), timing(steps = [1, 3, settle]))]
pub fn keypad(rows: u8, cols: u8, settle: u8) {
    assert!((1..=5).contains(&rows), "sensing::keypad: 1 to 5 rows");
    assert!(cols >= 1 && rows * cols <= 32, "sensing::keypad: up to 32 keys");
    assert!((1..=32).contains(&settle), "sensing::keypad: settle of 1 to 32 steps");
    set(pins, 0);
    loop {
        pull();
        for r in 0..rows {
            set(pindirs, 1 << r).delay(settle - 1);
            shift_in(pins, cols);
        }
        set(pindirs, 0);
        push();
    }
}

/// The keys pressed in a [`keypad`] word, as (row, column).
pub fn pressed(word: u32, rows: u8, cols: u8) -> Vec<(u8, u8)> {
    let mut keys = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            if word >> ((rows - 1 - r) * cols + c) & 1 == 0 {
                keys.push((r, c));
            }
        }
    }
    keys
}
