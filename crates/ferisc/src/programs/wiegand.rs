//! Wiegand: the interface of access control card readers and keypads. Two
//! open-collector lines, D0 and D1, idle high; a short low pulse on D0 is a
//! 0, on D1 a 1, about 1 to 2 ms apart. Frames are 26 bits (H10301: even
//! parity, 8-bit facility code, 16-bit card number, odd parity), 34 or 37.

use crate::prelude::*;

/// Receiver: IN starts at D0, D1 is the next GPIO. `bits` bits per frame
/// (1 to 32): one word per frame, the first bit at the top of the `bits`
/// low bits. The lines are sampled every step; a step of a few
/// microseconds (pulses last 20 to 100 us) is enough. Frames are counted,
/// not timed: a reader with another frame length puts the receiver out of
/// step until a restart.
#[program(shift(autopush, in_right = false, push_threshold = bits), timing(steps = [3, 4]))]
pub fn rx(bits: u8) {
    assert!((1..=32).contains(&bits), "wiegand::rx: 1 to 32 bits");
    y = 3;
    loop {
        // A pulse: D0 low (x = 0b10, bit 0) or D1 low (x = 0b01, bit 1).
        loop {
            osr = pins;
            shift_out(x, 2);
            if x != y {
                break;
            }
        }
        shift_in(x, 1);
        // Its end: both lines high again.
        loop {
            osr = pins;
            shift_out(x, 2);
            if x == y {
                break;
            }
        }
    }
}

/// Transmitter: D0 is the first SET pin and D1 the next GPIO, both driven
/// (put open-collector buffers in front for a real panel). A pulse lasts
/// `pulse_steps` steps (1 to 32) and the next one starts
/// `32 * (gap + 1) + 2` steps later. `bits` bits per frame (1 to 32), at
/// the top of each word. Before enabling, the host sets both lines high
/// (`set(pins, 3)`).
#[program(set_count = 2, shift(autopull, out_right = false, pull_threshold = bits), timing(steps = [37, pulse_steps, pulse_steps + 1], data_dependent))]
pub fn tx(bits: u8, pulse_steps: u8, gap: u8) {
    assert!((1..=32).contains(&bits), "wiegand::tx: 1 to 32 bits");
    assert!((1..=32).contains(&pulse_steps), "wiegand::tx: pulses of 1 to 32 steps");
    assert!(gap <= 31, "wiegand::tx: gap of 0 to 31");
    loop {
        shift_out(x, 1);
        if x == 0 {
            set(pins, 0b10).delay(pulse_steps - 1);
        } else {
            set(pins, 0b01).delay(pulse_steps - 1);
        }
        set(pins, 0b11);
        y = gap;
        for _ in 0..=y {
            nop().delay(31);
        }
    }
}

/// A 26-bit H10301 frame (for `bits` 26): even parity over the first 12
/// bits, facility code, card number, odd parity over the last 12 bits.
pub const fn h10301(facility: u8, card: u16) -> u32 {
    let data = (facility as u32) << 16 | card as u32;
    let even = (data >> 12).count_ones() & 1;
    let odd = 1 ^ ((data & 0xFFF).count_ones() & 1);
    even << 25 | data << 1 | odd
}
