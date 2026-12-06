//! SPI, clocked by the side-set pin.

use crate::prelude::*;

/// Mode 0 master: MOSI is the OUT pin, SCK the side-set pin, MISO the IN
/// pin. SCK stays low for `low_steps` and high for `high_steps` (1 to 16 each).
///
/// MOSI changes when SCK falls and MISO is sampled when SCK rises. The chip
/// sees its inputs two system clocks late (input synchroniser), so the low
/// phase must cover the device's output delay plus those two clocks.
///
/// Frames of `bits` bits (1 to 32), most significant bit first, with
/// autopull and autopush: the host queues one frame per word, at the top,
/// and reads the received frame at the bottom of a word.
#[program(
    side_set = 1,
    out_count = 1,
    shift(autopush, autopull, in_right = false, out_right = false, push_threshold = bits, pull_threshold = bits),
)]
pub fn master(low_steps: u8, high_steps: u8, bits: u8) {
    assert!(
        (1..=16).contains(&low_steps) && (1..=16).contains(&high_steps),
        "spi::master: phases of 1 to 16 steps"
    );
    loop {
        shift_out(pins, 1).side(0).delay(low_steps - 1);
        shift_in(pins, 1).side(1).delay(high_steps - 1);
    }
}
