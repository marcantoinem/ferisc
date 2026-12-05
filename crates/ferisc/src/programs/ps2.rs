//! PS/2 keyboards and mice: an 11-bit frame (start, 8 data bits least
//! significant first, odd parity, stop) clocked by the device.

use crate::prelude::*;

/// Receiver for frames a device sends: IN starts at DATA, and CLK is the
/// next GPIO (`pin(1)`). Both are open collector on the device side, with
/// pull-ups; the program only reads them. Data is valid on the falling edge
/// of CLK (10 to 16.7 kHz). A step is 2.5 to 5 us: `CLKDIV` 239 at 60 MHz
/// (4 us).
///
/// One word per frame, the 11 bits in order from bit 0: start (0), the
/// byte, parity, stop (1). [`decode`] checks them.
///
/// Inside a frame, CLK that stays high or low for 31 steps (124 us at
/// 4 us, more than a whole clock period) ends it: a frame the device gave
/// up, or one the host stopped by holding CLK low, is dropped, and the next
/// one starts at its start bit.
#[program(wait_timeout, shift(in_right = true))]
pub fn rx() {
    'frame: loop {
        // Between frames CLK is high for as long as it takes.
        loop {
            x = 31;
            wait(pin(1) == 1);
            if x != 0 {
                break;
            }
        }
        isr = null;
        y = 10;
        loop {
            x = 31;
            wait(pin(1) == 0);
            if x != 0 {
                break;
            }
        }
        'bits: loop {
            shift_in(pins, 1);
            x = 31;
            wait(pin(1) == 1);
            if x == 0 {
                continue 'frame;
            }
            if !dec(y) {
                break 'bits;
            }
            x = 31;
            wait(pin(1) == 0);
            if x == 0 {
                continue 'frame;
            }
        }
        shift_in(null, 21);
        push();
    }
}

/// What is wrong with a frame from [`rx`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    Start,
    Parity,
    Stop,
}

/// The byte of a frame from [`rx`], after checking start, parity and stop.
pub fn decode(word: u32) -> Result<u8, FrameError> {
    let byte = (word >> 1) as u8;
    if word & 1 != 0 {
        Err(FrameError::Start)
    } else if (word >> 1 & 0x1FF).count_ones() % 2 != 1 {
        Err(FrameError::Parity)
    } else if word >> 10 & 1 != 1 {
        Err(FrameError::Stop)
    } else {
        Ok(byte)
    }
}
