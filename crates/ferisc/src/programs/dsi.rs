//! DSI (Digital Serial Interface, Tridonic), the lighting bus before DALI: one
//! 8-bit level per frame (0 to 255 for 0 to 100 %), bi-phase coded at 600
//! bit/s: a start bit (a 0), the 8 bits most significant first, then the bus
//! idle for two bits. On an idle-high bus a 1 is low then high, as for DALI.

use crate::prelude::*;

/// Transmitter: the OUT and SET pin drives the bus interface; set it to its
/// idle level before enabling. `idle_high` is true for an interface whose input
/// is high when the bus is idle (sigrok's "active-low"). A half bit is
/// `half_steps` steps (3 to 32): 16 steps at `CLKDIV` 3124 and 60 MHz give 600
/// bit/s. One level per word, in bits 31 to 24.
#[program(out_count = 1, set_count = 1, shift(out_right = false), timing(steps = [half_steps, 4 * half_steps]))]
pub fn tx(half_steps: u8, idle_high: bool) {
    assert!((3..=32).contains(&half_steps), "dsi::tx: half bits of 3 to 32 steps");
    let h = half_steps;
    let idle = u8::from(idle_high);
    let active = 1 - idle;
    loop {
        pull();
        // Start bit, a 0: the idle level, then the other.
        set(pins, idle).delay(h - 1);
        set(pins, active).delay(h - 3);
        x = 7;
        for _ in 0..=x {
            shift_out(y, 1);
            if idle_high {
                #[delay(h - 1)]
                pins = !y;
                #[delay(h - 3)]
                pins = y;
            } else {
                #[delay(h - 1)]
                pins = y;
                #[delay(h - 3)]
                pins = !y;
            }
        }
        nop();
        // Two bits of idle bus; the `pull` ends the last one.
        set(pins, idle).delay(h - 1);
        nop().delay(h - 1);
        nop().delay(h - 1);
        nop().delay(h - 2);
    }
}
