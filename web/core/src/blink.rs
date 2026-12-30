//! Blink: the smallest program, in the Rust frontend (docs/frontend.md).
//! GPIO 8 (uo[0]) toggles every `half` steps. With CLKDIV 3 a step is 4
//! cycles of the 60 MHz clock: blink(32) gives a period of 2 x 32 x 4 =
//! 256 cycles.
//!
//! Registers and instructions (`set`, `pins`) run on the chip; everything
//! else is ordinary Rust, run when the program is built (`half - 1`, the
//! assert). The final `loop` becomes the hardware wrap: no jump.
use ferisc::prelude::*;

#[program(set_count = 1)]
pub fn blink(half: u8) {
    assert!((1..=32).contains(&half), "blink: half of 1 to 32 steps");
    loop {
        set(pins, 1).delay(half - 1); // SET pins (set_base, 1 pin) high
        set(pins, 0).delay(half - 1);
    }
}
