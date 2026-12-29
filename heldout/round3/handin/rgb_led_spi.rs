//! rgb_led_spi: WS2801 LED strip (see TASKS.md).
//!
//! DATA is the OUT pin (output GPIO 8), CLK the side-set pin (output GPIO 9).
//! A step is 200 ns (12 system clocks). Each bit: CLK falls, one step later
//! DATA changes, one more step later CLK rises and stays high for 2 steps:
//! 800 ns a bit (1.25 MHz), each half 400 ns. Between two LEDs the low half
//! is longer (1.2 us, still a period of 1.6 us). After the last LED of a
//! frame CLK stays low for about 546 us before the next word is taken.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// 12 system clocks a step: 200 ns at 60 MHz.
pub const CLKDIV: u32 = 11;

/// DATA on GPIO 8 (OUT), CLK on GPIO 9 (side-set).
pub fn pins() -> Pins {
    Pins { out_base: 8, set_base: 8, side_base: 9, in_base: 0, jmp_pin: 0 }
}

/// One host word per LED: bits 23:0 0xRRGGBB, bit 24 set on the last LED of
/// a frame. Shifts left, so the colour bits go out most significant first.
#[program(
    side_set = 1,
    out_count = 1,
    shift(out_right = false, in_right = false),
    timing(steps = [1, 2, 3, 4, 5, 6, 27], data_dependent),
)]
fn ws2801() {
    loop {
        pull().side(0); // CLK low (it already is, but for the first word)
        shift_out(null, 7).side(0); // bits 31:25
        shift_out(y, 1).side(0); // bit 24: last LED of the frame
        #[side(0)]
        x = 23;
        #[side(1)]
        #[delay(1)]
        for _ in 0..=x {
            nop().side(0); // CLK falls
            shift_out(pins, 1).side(0); // DATA changes while CLK is low
            // the loop jump: CLK high for 2 steps
        }
        if (y != 0).side(0) {
            // Latch: CLK low for 5 x 546 steps (546 us), then the next frame.
            #[side(0)]
            y = 4;
            #[side(0)]
            for _ in 0..=y {
                #[side(0)]
                x = 31;
                #[side(0)]
                for _ in 0..=x {
                    nop().side(0).delay(15);
                }
            }
        }
    }
}

/// The program, built.
pub fn program() -> Program {
    ws2801()
}

/// No set-up: CLK and DATA are outputs at 0 after reset.
pub fn init() -> Vec<u16> {
    Vec::new()
}

/// The host word for one LED (not required by the task; the judge builds the
/// words itself).
pub fn led(rgb: u32, last: bool) -> u32 {
    (rgb & 0x00FF_FFFF) | u32::from(last) << 24
}
