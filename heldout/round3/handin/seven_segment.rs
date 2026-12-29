//! seven_segment: your hand-in (see TASKS.md).
//!
//! Multiplexed 4-digit display. Segments a..dp on GPIO 0 to 7 (OUT group),
//! digit selects 0 to 3 on outputs GPIO 8 to 11 (SET group). Steps of 1 us
//! (`CLKDIV` 59 at 60 MHz): each select is on for exactly 1000 steps, and all
//! selects are off for exactly 30 steps between two digits. The segments
//! change half way through that gap, never while a select is on.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// One step every 60 system clocks: 1 us.
pub const CLKDIV: u32 = 59;

/// Segments: OUT group at GPIO 0 (8 pins). Selects: SET group at GPIO 8
/// (4 pins).
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 8, side_base: 0, in_base: 0, jmp_pin: 0 }
}

/// The display program.
///
/// Before the first word every select stays off (outputs reset to 0). The
/// word is kept in X; before each digit 0 the TX FIFO is drained without
/// blocking (8 times `pull noblock; mov x, osr`: an empty FIFO reloads X),
/// so the latest word the host queued is shown from that digit 0 on.
#[program(out_count = 8, set_count = 4, timing(steps = [7, 15, 23, 1000]))]
fn display() {
    // Segment pins 0 to 7 are bidirectional pads: make them outputs.
    osr = !null;
    shift_out(pindirs, 8);
    // Nothing is shown before the first word.
    pull();
    x = osr;
    loop {
        // Take the latest word, if any: 16 steps, always.
        for _ in 0..8 {
            pull().noblock();
            x = osr;
        }
        for k in 0..4u32 {
            // Segments of digit k, 15 steps after the previous select went
            // off (7 + 16 after digit 3, across the drain).
            if k == 0 {
                shift_out(pins, 8).delay(6);
            } else {
                shift_out(pins, 8).delay(14);
            }
            // Select k on for 1000 steps: 32 + 30 * 32 + 8.
            set(pins, 1 << k).delay(31);
            for _ in 0..30 {
                nop().delay(31);
            }
            nop().delay(7);
            // All selects off; 30 steps until the next select goes on.
            if k == 3 {
                set(pins, 0).delay(6);
            } else {
                set(pins, 0).delay(14);
            }
        }
    }
}

/// The program, built.
pub fn program() -> Program {
    display()
}

/// No set-up instructions: the program makes GPIO 0 to 7 outputs itself.
pub fn init() -> Vec<u16> {
    Vec::new()
}

/// The host word for four segment bytes, digit 0 first (bit 0 = segment a,
/// bit 7 = dp).
pub fn segments(digits: [u8; 4]) -> u32 {
    u32::from_le_bytes(digits)
}
