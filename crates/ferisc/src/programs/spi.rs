//! SPI, clocked by the side-set pin.

use crate::program;

/// Mode 0 master: MOSI is the OUT pin, SCK the side-set pin, MISO the IN
/// pin. SCK stays low for `low_steps` and high for `high_steps` (1 to 16 each).
///
/// MOSI changes when SCK falls and MISO is sampled when SCK rises. The chip
/// sees its inputs two system clocks late (input synchroniser), so the low
/// phase must cover the device's output delay plus those two clocks.
///
/// Frame size and bit order come from the shift configuration: use autopull
/// and autopush with both thresholds at the frame size.
#[program(side_set = 1)]
pub fn master(low_steps: u8, high_steps: u8) {
    assert!((1..=16).contains(&low_steps) && (1..=16).contains(&high_steps), "spi::master: phases of 1 to 16 steps");
    loop {
        out(pins, 1).side(0).delay(low_steps - 1);
        in_(pins, 1).side(1).delay(high_steps - 1);
    }
}
