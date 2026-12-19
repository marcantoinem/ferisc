//! BiSS-C (unidirectional, point to point): absolute encoders of motion
//! control. The controller clocks MA; the encoder acknowledges by pulling
//! SLO low at the second rising edge, holds it low while it samples, then
//! sends a start bit (high), a CDS bit, the position most significant
//! first, the error and warning bits (active low) and an inverted CRC-6
//! (x^6 + x + 1), a bit per rising edge of MA. After the frame MA stays
//! high and the encoder holds SLO low for its timeout (about 20 us).

use crate::prelude::*;

/// Controller: side-set is MA (idle high, through an RS-422 driver), the
/// IN pin is SLO and also the `jmp_pin`. A period of MA is about
/// `2 * half_steps` steps (3 to 16): each bit is read at the end of the
/// high half, `half_steps - 1` steps after the encoder put it out, which
/// must cover its delay and the cable's (BiSS controllers compensate the
/// line delay; here the clock is slow enough instead). For each word the
/// host queues (any value), one frame: the `bits` bits after the start
/// bit (CDS, position, error, warning, CRC: 10 to 32) at the bottom of a
/// word, which [`split`] checks. The host waits out the timeout between
/// frames.
#[program(side_set = 1, shift(in_right = false), timing(steps = [1, 2, 5, half_steps - 1, half_steps]))]
pub fn read(bits: u8, half_steps: u8) {
    assert!((10..=32).contains(&bits), "biss::read: 10 to 32 bits");
    assert!((3..=16).contains(&half_steps), "biss::read: half periods of 3 to 16 steps");
    let h = half_steps;
    loop {
        pull().side(1);
        #[side(1)]
        x = bits - 1;
        // Clock until the acknowledge (SLO low), then the start bit.
        'ack: loop {
            nop().side(0).delay(h - 1);
            nop().side(1).delay(h - 2);
            if jmp_pin().side(1) {
                continue 'ack;
            }
            #[side(1)]
            break;
        }
        'start: loop {
            nop().side(0).delay(h - 1);
            nop().side(1).delay(h - 2);
            if jmp_pin().side(1) {
                break;
            }
            #[side(1)]
            continue 'start;
        }
        #[side(1)]
        for _ in 0..=x {
            nop().side(0).delay(h - 1);
            nop().side(1).delay(h - 2);
            shift_in(pins, 1).side(1);
        }
        push().side(1);
    }
}

/// CRC-6 of BiSS (x^6 + x + 1, initial 0) over the low `n` bits of
/// `bits`, most significant first; the encoder sends it inverted.
pub const fn crc6(bits: u32, n: u8) -> u8 {
    let mut crc = 0u8;
    let mut i = n;
    while i > 0 {
        i -= 1;
        let bit = (bits >> i & 1) as u8;
        let top = crc >> 5 & 1;
        crc = (crc << 1) & 0x3F;
        if top ^ bit == 1 {
            crc ^= 0x03;
        }
    }
    crc
}

/// A frame from [`read`] with a `position_bits` position: (position,
/// error, warning) with error and warning true when active, `None` if the
/// CRC is wrong.
pub const fn split(word: u32, position_bits: u8) -> Option<(u32, bool, bool)> {
    let n = position_bits + 2;
    let payload = word >> 6 & ((1u64 << n) - 1) as u32;
    let crc = !(word as u8) & 0x3F;
    if crc6(payload, n) != crc {
        return None;
    }
    Some((payload >> 2, payload >> 1 & 1 == 0, payload & 1 == 0))
}

/// The bits an encoder sends after its start bit (CDS 0, position, error
/// and warning inactive unless set, inverted CRC), for models and tests.
pub const fn frame(position: u32, position_bits: u8, error: bool, warning: bool) -> u32 {
    let payload = (position & ((1u64 << position_bits) - 1) as u32) << 2 | (!error as u32) << 1 | !warning as u32;
    let crc = !crc6(payload, position_bits + 2) & 0x3F;
    payload << 6 | crc as u32
}
