//! SWD (Arm Serial Wire Debug): the two-wire debug port of Cortex-M chips.

use crate::prelude::*;

/// Probe: SWDIO is the OUT, SET and IN pin (one of the bidirectional GPIOs
/// 0 to 7), side-set is SWCLK. SWCLK is low for `low_steps` and high for
/// `high_steps` (2 to 17 each); the probe drives SWDIO while SWCLK is low
/// and samples it as SWCLK rises, as the target does.
///
/// The host queues commands built with [`write`] and [`read`], each 1 to 32
/// cycles of SWCLK: a write drives the bits of its data word from bit 0, a
/// read releases SWDIO and returns one word with the `n` bits sampled at its
/// top, the first in bit `32 - n`: [`sampled`] shifts them down. A turnaround is a
/// one-cycle read whose word the host drops. A transaction is then: write 8
/// (request), read 1 (turnaround), read 3 (ACK), and read 32 and read 1
/// (data and parity) then a write turnaround, or read 1 and write 33 as
/// write 32 and write 1. Before enabling, the host runs `set(pins, 0)`.
#[program(
    side_set = 1,
    out_count = 1,
    set_count = 1,
    shift(out_right = true, in_right = true)
, timing(steps = [2, 4, 6, high_steps, low_steps, low_steps + 1]))]
pub fn probe(low_steps: u8, high_steps: u8) {
    assert!(
        (2..=17).contains(&low_steps) && (2..=17).contains(&high_steps),
        "swd::probe: phases of 2 to 17 steps"
    );
    let (low, high) = (low_steps - 2, high_steps - 2);
    loop {
        pull().side(0);
        shift_out(x, 5).side(0); // cycles minus one
        shift_out(y, 1).side(0);
        if (y == 0).side(0) {
            // Write: the data word follows.
            set(pindirs, 1).side(0);
            pull().side(0);
            #[side(1)]
            #[delay(high)]
            for _ in 0..=x {
                shift_out(pins, 1).side(0).delay(low + 1);
                nop().side(1);
            }
        } else {
            set(pindirs, 0).side(0);
            #[side(1)]
            #[delay(high)]
            for _ in 0..=x {
                nop().side(0).delay(low + 1);
                shift_in(pins, 1).side(1);
            }
            push().side(0);
        }
    }
}

/// A [`probe`] command that drives the low `bits` bits of `data` (1 to 32),
/// bit 0 first. Queue the data word right after it.
pub const fn write(bits: u8) -> u32 {
    assert!(bits >= 1 && bits <= 32);
    (bits - 1) as u32
}

/// A [`probe`] command that samples `bits` bits (1 to 32).
pub const fn read(bits: u8) -> u32 {
    assert!(bits >= 1 && bits <= 32);
    (bits - 1) as u32 | 1 << 5
}

/// The 8-bit request of an SWD transaction: start, APnDP, RnW, `A[3:2]`,
/// parity, stop, park, bit 0 first.
pub const fn request(ap: bool, read: bool, address: u8) -> u32 {
    let a = (address >> 2) & 3;
    let parity = (ap as u8 + read as u8 + (a & 1) + (a >> 1)) & 1;
    1 | (ap as u32) << 1 | (read as u32) << 2 | (a as u32) << 3 | (parity as u32) << 5 | 1 << 7
}

/// The `bits` bits of a word returned for [`read`]`(bits)`, first in bit 0.
pub const fn sampled(word: u32, bits: u8) -> u32 {
    if bits >= 32 {
        word
    } else {
        word >> (32 - bits)
    }
}
