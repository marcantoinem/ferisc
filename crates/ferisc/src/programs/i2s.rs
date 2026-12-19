//! I2S (Philips): stereo audio to a DAC or codec.

use crate::prelude::*;

/// Side-set values: bit 0 is BCLK, bit 1 is LRCLK (word select).
const LEFT_LOW: u8 = 0b00;
const LEFT_HIGH: u8 = 0b01;
const RIGHT_LOW: u8 = 0b10;
const RIGHT_HIGH: u8 = 0b11;

/// Transmitter: OUT is the data pin; side-set is BCLK then LRCLK (two
/// GPIOs). `bits` bits per channel (2 to 32), most significant first; a
/// bit is two steps, so BCLK is the step rate divided by 2: [`step_hz`]
/// gives the step rate for a sample rate. 48 kHz with 16 bits is BCLK
/// 1.536 MHz, steps at 3.072 MHz, 19.53125 clocks at 60 MHz: exactly
/// `CLKDIV` 0x00880012 with the fractional divider (every frame 1,250
/// clocks; BCLK half periods of 19 or 20 clocks). 44.1 kHz comes within
/// 33 ppm.
///
/// LRCLK is low for the left channel and changes one BCLK before the first
/// bit of a channel, as I2S requires. Data changes on the falling edge of
/// BCLK. With 16 bits or less, the host queues one word per frame, left
/// sample at the top then right sample; with more, one word per sample, at
/// the top.
/// Step rate of [`tx`] for `sample_rate` stereo frames per second of `bits`
/// bits per channel: 2 channels, 2 steps per bit. For
/// [`Program::registers_at`](crate::Program::registers_at).
pub const fn step_hz(sample_rate: u64, bits: u8) -> u64 {
    sample_rate * 2 * bits as u64 * 2
}

#[program(
    side_set = 2,
    out_count = 1,
    shift(autopull, out_right = false, pull_threshold = if bits <= 16 { 2 * bits } else { bits }),
    timing(steps = [1]),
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

/// Receiver and clock master, for an ADC or a microphone (INMP441, ...):
/// the IN pin is the data, side-set is BCLK then LRCLK as for [`tx`]. A bit
/// is 4 steps, 2 with BCLK low then 2 high, and the data is read as BCLK
/// rises: BCLK is the step rate divided by 4 ([`rx_step_hz`]). The data
/// is read 3 system clocks after BCLK falls (2 of them in the input
/// synchroniser), so `CLKDIV` must be at least 1 for the ADC's new bit to
/// be seen: BCLK up to 7.5 MHz at 60 MHz. `bits` bits
/// per channel (2 to 32), most significant first. With 16 bits or less,
/// one word per frame, left sample in the top half then right sample; with
/// more, one word per sample, at the bottom. The first frame after a start
/// has no LRCLK edge before its left sample, which an ADC may not send.
#[program(
    side_set = 2,
    shift(autopush, in_right = false, push_threshold = if bits <= 16 { 2 * bits } else { bits }),
    timing(steps = [2]),
)]
pub fn rx(bits: u8) {
    assert!(
        (2..=32).contains(&bits),
        "i2s::rx: 2 to 32 bits per channel"
    );
    // Whole channels from the start, so that the words hold whole frames.
    #[side(LEFT_LOW)]
    x = bits - 2;
    loop {
        // Left channel, all but its last bit.
        #[side(LEFT_HIGH)]
        for _ in 0..=x {
            nop().side(LEFT_LOW).delay(1);
            shift_in(pins, 1).side(LEFT_HIGH);
        }
        // Its last bit, LRCLK already high.
        #[side(RIGHT_LOW)]
        #[delay(1)]
        x = bits - 2;
        shift_in(pins, 1).side(RIGHT_HIGH).delay(1);
        #[side(RIGHT_HIGH)]
        for _ in 0..=x {
            nop().side(RIGHT_LOW).delay(1);
            shift_in(pins, 1).side(RIGHT_HIGH);
        }
        #[side(LEFT_LOW)]
        #[delay(1)]
        x = bits - 2;
        shift_in(pins, 1).side(LEFT_HIGH).delay(1);
    }
}

/// Step rate of [`rx`]: 2 channels, 4 steps per bit.
pub const fn rx_step_hz(sample_rate: u64, bits: u8) -> u64 {
    sample_rate * 2 * bits as u64 * 4
}
