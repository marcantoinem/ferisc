//! PS/2 keyboards and mice: an 11-bit frame (start, 8 data bits least
//! significant first, odd parity, stop) clocked by the device.

use crate::prelude::*;

/// Receiver for frames a device sends: IN starts at DATA, and CLK is the
/// next GPIO (`pin(1)`). Both are open collector on the device side, with
/// pull-ups; the program only reads them. Data is valid on the falling edge
/// of CLK (10 to 16.7 kHz), so any step rate above 1 MHz will do.
///
/// One word per frame, the 11 bits in order from bit 0: start (0), the
/// byte, parity, stop (1). [`decode`] checks them.
#[program(shift(in_right = true))]
pub fn rx() {
    loop {
        x = 10;
        for _ in 0..=x {
            wait(pin(1) == 0);
            shift_in(pins, 1);
            wait(pin(1) == 1);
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
