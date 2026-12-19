//! SENT (SAE J2716): single-edge nibble transmission, used by automotive
//! sensors (throttle position, pressure, temperature). Each nibble is the
//! time between two falling edges: 12 + value ticks.

use crate::prelude::*;

/// Transmitter (a sensor): the SET pin is the output, idle high. A step is
/// a tick, 3 us typically (`CLKDIV` 179 at 60 MHz). For each word the host
/// queues, a frame: the synchronisation pulse (56 ticks), then the 8
/// nibbles of the word from the top: status, 6 data nibbles and the CRC
/// (which the host computes). Every pulse is low for 5 ticks. Frames follow
/// each other with no pause pulse. The falling edge that ends the last
/// nibble of a frame is the start of the next synchronisation pulse, so on
/// an empty FIFO the program sends that pulse and the line then rests high
/// until the next frame, which starts with its nibbles: a receiver sees one
/// long synchronisation period, which it must not count against the tick.
#[program(set_count = 1, shift(autopull, out_right = false, pull_threshold = 32), timing(steps = [5, 7, 51], data_dependent))]
pub fn tx() {
    loop {
        set(pins, 0).delay(4);
        set(pins, 1).delay(31);
        nop().delay(16);
        y = 7;
        for _ in 0..=y {
            shift_out(x, 4);
            set(pins, 0).delay(4);
            set(pins, 1).delay(3);
            for _ in 0..=x {}
        }
        nop();
    }
}

/// A frame word for [`tx`] from its 8 nibbles, status first.
pub fn frame(nibbles: [u8; 8]) -> u32 {
    nibbles.iter().fold(0u32, |w, &n| w << 4 | u32::from(n & 15))
}
