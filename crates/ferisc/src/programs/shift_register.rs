//! Shift registers: 74HC595 (serial in, parallel out) and 74HC165
//! (parallel in, serial out), to add outputs or inputs over 3 pins.

use crate::prelude::*;

/// 74HC595 chain: the OUT pin is SER (data), side-set bit 0 SRCLK (shift
/// clock), side-set bit 1 RCLK (latch). For each word the host queues, the
/// program shifts `bits` bits (1 to 32, most significant first, at the top
/// of the word) then pulses RCLK, so the outputs change all at once. A
/// bit takes 2 steps (the 74HC595 runs at 25 MHz and more, so `CLKDIV` 0
/// works with short wires).
#[program(side_set = 2, out_count = 1, shift(autopull, out_right = false, pull_threshold = bits), timing(steps = [1, 2]))]
pub fn out(bits: u8) {
    assert!((1..=32).contains(&bits), "shift_register::out: 1 to 32 bits");
    loop {
        #[side(0)]
        x = bits - 1;
        #[side(1)]
        for _ in 0..=x {
            shift_out(pins, 1).side(0);
            nop().side(1);
        }
        nop().side(2);
    }
}

/// 74HC165 chain: the IN pin is QH (data), side-set bit 0 CLK, side-set
/// bit 1 SH/LD (low loads the inputs). For each word the host queues (any
/// value), the program loads the inputs, then reads `bits` bits (1 to 32)
/// and returns them at the bottom of a word, the first one read (H of the
/// last chip) as the most significant. A bit takes 3 steps; the data is
/// read two steps after the clock edge, so `CLKDIV` must be at least 1 (the
/// input synchroniser takes two system clocks).
#[program(side_set = 2, shift(in_right = false), timing(steps = [1, 2]))]
pub fn input(bits: u8) {
    assert!((1..=32).contains(&bits), "shift_register::input: 1 to 32 bits");
    loop {
        pull().side(2);
        #[side(0)]
        #[delay(1)]
        x = bits - 1;
        #[side(3)]
        for _ in 0..=x {
            #[side(2)]
            shift_in(pins, 1);
            nop().side(3);
        }
        push().side(2);
    }
}
