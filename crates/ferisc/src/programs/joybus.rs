//! Nintendo 64 and GameCube controllers (joybus): one open-drain line with
//! a pull-up, 4 us bits, a 1 being 1 us low then 3 us high and a 0 3 us low
//! then 1 us high; the console's command ends with a 1 us low stop bit, the
//! controller answers at once with its own bits and stop bit.

use crate::prelude::*;

/// The console's side: SET, OUT and IN are the data line, on GPIO 0 to 7
/// (driven low through its pin direction). Steps of 0.5 us (`CLKDIV` 29
/// at 60 MHz). For each transaction the host queues [`command`]'s two
/// words; the program sends the command bits and the stop bit, then reads
/// the answer, one byte per word (at the bottom). A controller that does
/// not answer stalls it: the host restarts it.
#[program(set_count = 1, out_count = 1, shift(autopush, out_right = false, in_right = false, push_threshold = 8), timing(steps = [2, 4, 6], after_wait = [4, 6]))]
pub fn host() {
    set(pins, 0);
    loop {
        pull();
        shift_out(x, 8);
        shift_out(y, 24);
        pull();
        for _ in 0..=x {
            set(pindirs, 1).delay(1);
            shift_out(pindirs, 1).delay(3);
            set(pindirs, 0);
        }
        set(pindirs, 1).delay(1);
        set(pindirs, 0);
        for _ in 0..=y {
            wait(pin(0) == 0).delay(3);
            shift_in(pins, 1);
            wait(pin(0) == 1);
        }
    }
}

/// The words of a transaction for [`host`]: `bits` bits of `command`
/// (8 to 24, at the bottom) and an answer of `answer_bytes` bytes.
pub fn command(command: u32, bits: u8, answer_bytes: u8) -> [u32; 2] {
    assert!((1..=24).contains(&bits) && (1..=32).contains(&answer_bytes));
    // The program drives the line low (pin direction 1) for a 0.
    let inverted = !command << (32 - u32::from(bits));
    [u32::from(bits - 1) << 24 | (8 * u32::from(answer_bytes) - 1), inverted]
}

/// N64: controller status (identity) request, answered with 3 bytes.
pub const N64_INFO: (u32, u8, u8) = (0x00, 8, 3);
/// N64: button and stick state, answered with 4 bytes.
pub const N64_STATE: (u32, u8, u8) = (0x01, 8, 4);
/// GameCube: poll with rumble off, answered with 8 bytes.
pub const GAMECUBE_POLL: (u32, u8, u8) = (0x40_0300, 24, 8);
