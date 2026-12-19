//! TDM audio (DSP mode, many channels on one data line): codecs, DACs and
//! microphone arrays with 4 to 16 slots per frame, a short frame sync
//! pulse and data read on the rising edge of BCLK.

use crate::prelude::*;

/// Side-set values: bit 0 is BCLK, bit 1 is the frame sync.
const LOW: u8 = 0b00;
const HIGH: u8 = 0b01;
const SYNC_LOW: u8 = 0b10;
const SYNC_HIGH: u8 = 0b11;

/// Transmitter and clock master: OUT is the data pin, side-set is BCLK
/// then FSYNC. A frame is `slots` slots (1 to 32) of `bits` bits (2 to
/// 32), `slots * bits` from 2 to 1,023; FSYNC is high for the first bit of
/// the frame (DSP mode B, or "TDM with no delay"; for mode A, the host
/// starts its data one bit late). A bit is 2 steps, data changing as BCLK
/// falls. One word per slot, at the top. The exact TDM rate of 8 slots of
/// 32 bits at 48 kHz, BCLK 12.288 MHz, is steps at 24.576 MHz: `CLKDIV`
/// 0x00710001 at 60 MHz with the fractional divider ([`step_hz`]).
#[program(side_set = 2, out_count = 1, shift(autopull, in_right = false, out_right = false, pull_threshold = bits), timing(steps = [1]))]
pub fn tx(slots: u8, bits: u8) {
    assert!((1..=32).contains(&slots), "tdm::tx: 1 to 32 slots");
    assert!((2..=32).contains(&bits), "tdm::tx: 2 to 32 bits per slot");
    let total = u16::from(slots) * u16::from(bits);
    assert!((2..=1023).contains(&total), "tdm::tx: 2 to 1,023 bits per frame");
    // Y = total - 2, built 5 bits at a time.
    let n = total - 2;
    #[side(LOW)]
    isr = null;
    #[side(LOW)]
    x = (n >> 5) as u8;
    shift_in(x, 5).side(LOW);
    #[side(LOW)]
    x = (n & 31) as u8;
    shift_in(x, 5).side(LOW);
    #[side(LOW)]
    y = isr;
    loop {
        shift_out(pins, 1).side(SYNC_LOW);
        #[side(SYNC_HIGH)]
        x = y;
        #[side(HIGH)]
        for _ in 0..=x {
            shift_out(pins, 1).side(LOW);
        }
    }
}

/// Step rate of [`tx`] for `sample_rate` frames per second.
pub const fn step_hz(sample_rate: u64, slots: u8, bits: u8) -> u64 {
    sample_rate * slots as u64 * bits as u64 * 2
}
