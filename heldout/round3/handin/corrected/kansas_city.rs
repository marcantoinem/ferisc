//! kansas_city: Kansas City standard cassette encoder, 300 baud, tone on
//! output GPIO 8 (a square wave).
//!
//! One step is 500 system clocks (8.333 us at 60 MHz), so a half period of
//! the 2400 Hz tone is 25 steps (208.333 us) and of the 1200 Hz tone 50
//! steps (416.667 us), exactly. Every bit starts with the line going high
//! and ends low: a 1 is 8 cycles (16 halves) of 25 steps, a 0 is 4 cycles
//! (8 halves) of 50 steps, 400 steps = 3333.3 us (300 baud) either way, so
//! bits join with no gap and no partial cycle. All the bookkeeping (next
//! bit, next frame, loop counter) runs inside the last low half of a bit.
//!
//! A frame is 11 bits from OSR, least significant first: start bit 0, the
//! 8 data bits, two stop bits 1. When the TX FIFO is empty at a frame
//! boundary the program sends one mark bit (OSR all ones) and looks again,
//! so a waiting byte starts at most one bit time (plus the frame in flight)
//! later and the tone never stops.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// 500 clocks a step (`[15:0]` = 499, no fraction).
pub const CLKDIV: u32 = 499;

/// SET group: one pin, output GPIO 8.
pub fn pins() -> Pins {
    Pins { out_base: 8, set_base: 8, side_base: 8, in_base: 8, jmp_pin: 8 }
}

/// The program, built.
pub fn program() -> Program {
    kcs_tx()
}

/// Nothing to set up: the program starts with a frame check, and its first
/// `set` drives the line.
pub fn init() -> Vec<u16> {
    Vec::new()
}

/// The TX word for one byte (bits 7:0).
pub fn byte(b: u8) -> u32 {
    u32::from(b)
}

/// Kansas City tone generator. Y counts the bits left in the frame, X holds
/// the bit being sent.
#[program(set_count = 1, shift(in_right = false, out_right = true), timing(steps = [25, 50]))]
fn kcs_tx() {
    loop {
        if dec(y) {
            // Next bit of the same frame: pad to the length of the frame
            // set-up below (10 steps on both paths). With `out`, `jmp !x`
            // and the loop counter `set x` that makes 13 steps before the
            // first edge, absorbed in the last low half of the previous bit.
            nop().delay(8);
        } else {
            // Frame boundary: a byte if one is waiting, else one mark bit.
            y = status;
            if y == 0 {
                pull().noblock();
                // ISR = ones above, the byte, then the start bit 0.
                isr = !null;
                shift_in(osr, 8);
                shift_in(null, 1);
                osr = isr;
                y = 10;
            } else {
                osr = !null;
                #[delay(4)]
                y = 0;
            }
        }
        shift_out(x, 1);
        if x == 0 {
            // 0: four cycles of 1200 Hz, eight halves of 50 steps.
            x = 2;
            while {
                set(pins, 1).delay(31);
                nop().delay(17);
                set(pins, 0).delay(31);
                nop().delay(16);
                dec(x)
            } {}
            set(pins, 1).delay(31);
            nop().delay(17);
            set(pins, 0).delay(31);
            nop().delay(4);
        } else {
            // 1: eight cycles of 2400 Hz, sixteen halves of 25 steps.
            x = 6;
            while {
                set(pins, 1).delay(24);
                set(pins, 0).delay(23);
                dec(x)
            } {}
            set(pins, 1).delay(24);
            set(pins, 0).delay(10);
        }
    }
}
