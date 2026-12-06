//! I2S (Philips): stereo audio to a DAC or codec.

use crate::prelude::*;

/// Side-set values: bit 0 is BCLK, bit 1 is LRCLK (word select).
const LEFT_LOW: u8 = 0b00;
const LEFT_HIGH: u8 = 0b01;
const RIGHT_LOW: u8 = 0b10;
const RIGHT_HIGH: u8 = 0b11;

/// Transmitter: OUT is the data pin; side-set is BCLK then LRCLK (two
/// GPIOs). `bits` bits per channel (2 to 32), most significant first; a
/// bit is two steps, so BCLK is the step rate divided by 2. 48 kHz with
/// 16 bits is BCLK 1.536 MHz: at 60 MHz, `CLKDIV` 18.5 does not exist, so
/// pick the codec's master clock as the system clock or accept 1.58 MHz.
///
/// LRCLK is low for the left channel and changes one BCLK before the first
/// bit of a channel, as I2S requires. Data changes on the falling edge of
/// BCLK. With 16 bits or less, the host queues one word per frame, left
/// sample at the top then right sample; with more, one word per sample, at
/// the top.
#[program(
    side_set = 2,
    out_count = 1,
    shift(autopull, out_right = false, pull_threshold = if bits <= 16 { 2 * bits } else { bits }),
)]
pub fn tx(bits: u8) {
    assert!(
        (2..=32).contains(&bits),
        "i2s::tx: 2 to 32 bits per channel"
    );
    loop {
        #[side(LEFT_HIGH)]
        x = bits - 2;
        #[side(LEFT_HIGH)]
        for _ in 0..=x {
            shift_out(pins, 1).side(LEFT_LOW);
        }
        shift_out(pins, 1).side(RIGHT_LOW); // last left bit, LRCLK goes high
        #[side(RIGHT_HIGH)]
        x = bits - 2;
        #[side(RIGHT_HIGH)]
        for _ in 0..=x {
            shift_out(pins, 1).side(RIGHT_LOW);
        }
        shift_out(pins, 1).side(LEFT_LOW); // last right bit, LRCLK goes low
    }
}
