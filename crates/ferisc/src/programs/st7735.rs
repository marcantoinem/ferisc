//! Sitronix ST7735 and ST7789 TFT controllers (the 128x160 and 240x240
//! SPI displays), also ILI9341 and the like: a write-only SPI link (mode
//! 0, most significant bit first) with a D/C line that tells commands
//! (low) from their parameters and pixel data (high), and CS low during
//! each byte.

use crate::prelude::*;

/// Writer: side-set SCK (bit 0) and CS (bit 1), OUT pin MOSI, SET pin D/C.
/// One byte per word, D/C in bit 8: [`command`] and [`data`]. SCK low then
/// high for `half_steps` steps (2 to 8): the ST7735 takes 15 MHz, so
/// `half_steps` 2 at 60 MHz. CS goes high between bytes, which the
/// controller allows (it latches each byte as its eighth bit is read).
#[program(side_set = 2, out_count = 1, set_count = 1, shift(out_right = false), timing(steps = [1, 2, 4, half_steps - 1, half_steps]))]
pub fn write(half_steps: u8) {
    assert!((2..=8).contains(&half_steps), "st7735::write: half periods of 2 to 8 steps");
    let h = half_steps;
    loop {
        pull().side(0b10);
        shift_out(null, 23).side(0b10);
        shift_out(x, 1).side(0b10);
        if (x == 0).side(0b10) {
            set(pins, 0).side(0b00);
        } else {
            set(pins, 1).side(0b00);
        }
        #[side(0b00)]
        x = 7;
        #[side(0b01)]
        #[delay(h - 2)]
        for _ in 0..=x {
            shift_out(pins, 1).side(0b00).delay(h - 1);
        }
        nop().side(0b00).delay(h - 1);
    }
}

/// A command byte for [`write`].
pub const fn command(c: u8) -> u32 {
    c as u32
}

/// A parameter or pixel byte for [`write`].
pub const fn data(d: u8) -> u32 {
    1 << 8 | d as u32
}

/// Command codes.
pub mod cmd {
    pub const SWRESET: u8 = 0x01;
    pub const SLPOUT: u8 = 0x11;
    pub const NORON: u8 = 0x13;
    pub const DISPON: u8 = 0x29;
    pub const CASET: u8 = 0x2A;
    pub const RASET: u8 = 0x2B;
    pub const RAMWR: u8 = 0x2C;
    pub const MADCTL: u8 = 0x36;
    pub const COLMOD: u8 = 0x3A;
}
