//! Siemens SDA 2506 (and SDA 2516, 2526...) serial EEPROMs: 128 bytes on a
//! clock, a data line and a chip enable. With CE high, command bits are
//! clocked in on rising clock edges: the data byte and the 7-bit address,
//! least significant bit first, then the command bit (1 for a write or
//! erase); CE then falls, with the data line low for a write and high for
//! an erase, and stays low while the cell is programmed.

use crate::prelude::*;

/// Writer: one command per word ([`write()`], [`erase`]). The side-set pin
/// is the clock (`half_steps` steps a phase, 1 to 16), the OUT pin the data
/// line, the SET pin CE. After CE falls it stays low for about
/// `16 * (busy + 1)` steps (the programming time), then rises.
#[program(side_set = 1, out_count = 1, set_count = 1, shift(out_right = true, pull_threshold = 32), timing(steps = [1, 2, half_steps, half_steps + 18], data_dependent))]
pub fn writer(half_steps: u8, busy: u8) {
    assert!((1..=16).contains(&half_steps), "sda2506::writer: 1 to 16 steps a phase");
    assert!(busy < 32, "sda2506::writer: busy of 0 to 31");
    loop {
        pull().side(0);
        set(pins, 1).side(0);
        #[side(0)]
        y = 15;
        #[side(1)]
        #[delay(half_steps - 1)]
        for _ in 0..=y {
            shift_out(pins, 1).side(0).delay(half_steps - 1);
        }
        // The data line for CE's fall: low to write, high to erase.
        shift_out(pins, 1).side(0).delay(half_steps - 1);
        set(pins, 0).side(0).delay(half_steps - 1);
        #[side(0)]
        y = busy;
        #[side(0)]
        #[delay(15)]
        while dec(y) {}
        set(pins, 1).side(0);
    }
}

fn command(address: u8, data: u8, erase: bool) -> u32 {
    assert!(address < 128, "sda2506: addresses 0 to 127");
    u32::from(data) | u32::from(address) << 8 | 1 << 15 | u32::from(erase) << 16
}

/// The word for [`writer`] that writes `data` at `address` (0 to 127).
pub fn write(address: u8, data: u8) -> u32 {
    command(address, data, false)
}

/// The word for [`writer`] that erases the byte at `address`.
pub fn erase(address: u8) -> u32 {
    command(address, 0xFF, true)
}
