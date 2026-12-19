//! 1-Wire (Dallas/Maxim: DS18B20 temperature sensors, iButtons, EEPROMs): a
//! bus controller with standard speed timing.

use crate::prelude::*;

/// Controller on one open-drain pin: SET, OUT and IN are the bus, which must
/// be one of the bidirectional GPIOs 0 to 7 with a pull-up. Before enabling,
/// the host runs `set(pins, 0)` and `set(pindirs, 0)`. Steps are 1 us:
/// `CLKDIV` 59 at 60 MHz.
///
/// The host queues one word per operation, built with [`reset`] or [`byte`]:
///
/// - a reset pulse (500 us low), then 70 us later a sample of the bus: the
///   reply is 0 when a device answered with its presence pulse;
/// - a byte, least significant bit first, in eight 67 us time slots. Each
///   slot pulls the bus low for 6 us, then releases it for a 1 or keeps it
///   low until 60 us for a 0, and samples the bus at 15 us. The reply is the
///   eight samples: the byte itself when writing, and the byte a device
///   sends when the host writes 0xFF, which is how 1-Wire reads.
#[program(set_count = 1, out_count = 1, shift(in_right = true), timing(steps = [6, 9, 13, 14, 33, 40, 41, 45, 69], data_dependent))]
pub fn controller() {
    loop {
        pull();
        osr = !osr; // a 1 releases the bus: direction 0
        shift_out(x, 1);
        if x == 0 {
            set(pindirs, 1); // reset pulse: 16 × 31 + 4 = 500 us
            x = 15;
            #[delay(1)]
            for _ in 0..=x {
                nop().delay(28);
            }
            set(pindirs, 0).delay(31); // release; presence pulse 15 to 60 us later
            nop().delay(31);
            nop().delay(4); // 70 us after the release
            shift_in(pins, 1);
            shift_in(null, 31);
            x = 13; // the rest of the 480 us presence window
            for _ in 0..=x {
                nop().delay(30);
            }
        } else {
            y = 7;
            for _ in 0..=y {
                set(pindirs, 1).delay(5); // 6 us low
                shift_out(pindirs, 1).delay(8); // the bit
                shift_in(pins, 1).delay(31); // sample at 15 us
                nop().delay(12);
                set(pindirs, 0).delay(4); // release at 61 us, 5 us recovery
            }
            shift_in(null, 24);
        }
        push();
    }
}

/// A [`controller`] word: reset pulse and presence detection.
pub const fn reset() -> u32 {
    1
}

/// A [`controller`] word: eight time slots for `value`. To read a byte,
/// write 0xFF.
pub const fn byte(value: u8) -> u32 {
    (value as u32) << 1
}
