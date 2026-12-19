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
#[program(wait_timeout, shift(in_right = true), timing(steps = [3], after_wait = [3]))]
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

/// Sender of host-to-device frames (commands to a keyboard: set LEDs
/// 0xED, reset 0xFF, ...): DATA and CLK on GPIO 0 to 7 in a row, open
/// drain (the SET pins are DATA then CLK, OUT and IN start at DATA). Steps
/// of 4 us (`CLKDIV` 239 at 60 MHz). For each word from [`command`] the
/// program holds CLK low for 128 us, pulls DATA low (the start bit) and
/// releases CLK; the device then clocks the 8 data bits, the parity and
/// the stop bit in, the program setting each one after a falling edge of
/// CLK, and answers with its ACK bit. One word comes back per command: 0
/// if the device acknowledged it. The device's answer (0xFA, ...) is a
/// device-to-host frame for [`rx`], which also sees this frame go by and
/// returns it: the host drops that echo. Before enabling, the host runs
/// `set(pins, 0)` and `set(pindirs, 0)`.
#[program(set_count = 2, out_count = 1, shift(out_right = true, in_right = false), timing(steps = [1, 3, 5, 32], after_wait = [1, 3]))]
pub fn host_tx() {
    loop {
        pull();
        set(pindirs, 0b10).delay(31); // CLK low: request to send
        set(pindirs, 0b11).delay(4);
        set(pindirs, 0b01); // CLK released, DATA low: start bit
        x = 9;
        for _ in 0..=x {
            wait(pin(1) == 0);
            shift_out(pindirs, 1);
            wait(pin(1) == 1);
        }
        // The device pulls DATA low with one more clock pulse: its ACK.
        wait(pin(1) == 0);
        shift_in(pins, 1);
        wait(pin(1) == 1);
        push();
    }
}

/// A word for [`host_tx`]: `byte`, its odd parity and the stop bit, as
/// pin directions (a 1 drives DATA low).
pub const fn command(byte: u8) -> u32 {
    let parity = 1 ^ (byte.count_ones() & 1);
    !(byte as u32 | parity << 8 | 1 << 9) & 0x3FF
}
