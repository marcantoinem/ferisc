//! DALI (IEC 62386): the lighting control bus. Bi-phase (Manchester) bits
//! of 833 us at 1,200 baud, a 1 being low then high (the IEEE 802.3
//! convention), on a bus that idles high. A frame is a start bit (a 1),
//! the data bits most significant first and two stop bits of idle line:
//! 16 bits for a forward frame from the control device (address, opcode),
//! 8 for a backward frame from a control gear, 24 or 32 for DALI-2 and
//! DALI+ forward frames.

use crate::prelude::*;

/// Transmitter: the OUT and SET pin drives the bus interface (high =
/// idle). A half bit is `half_steps` steps (3 to 32): 8 steps of 52.083 us,
/// `CLKDIV` 3124 at 60 MHz, give 1,200 baud exactly. One frame of `bits`
/// bits (1 to 32) per word, at the top; the line stays high for at least
/// the two stop bits after each frame. Drive the line high
/// (`set(pins, 1)`) before enabling. The timing between frames (settling
/// times) is the host's.
#[program(out_count = 1, set_count = 1, shift(out_right = false), timing(steps = [half_steps, 4 * half_steps]))]
pub fn tx(half_steps: u8, bits: u8) {
    assert!((3..=32).contains(&half_steps), "dali::tx: half bits of 3 to 32 steps");
    assert!((1..=32).contains(&bits), "dali::tx: 1 to 32 bits");
    let h = half_steps;
    loop {
        pull();
        // Start bit, a 1: low, then high until the first data bit.
        set(pins, 0).delay(h - 1);
        set(pins, 1).delay(h - 3);
        x = bits - 1;
        for _ in 0..=x {
            shift_out(y, 1);
            #[delay(h - 1)]
            pins = !y;
            #[delay(h - 3)]
            pins = y;
        }
        nop();
        // Two stop bits; the `pull` ends the last one.
        set(pins, 1).delay(h - 1);
        nop().delay(h - 1);
        nop().delay(h - 1);
        nop().delay(h - 2);
    }
}

/// Receiver: the IN pin is the bus interface's output (high = idle). Half
/// bits of `half_steps` steps (even, 4 to 16; 8 at `CLKDIV` 3124 for
/// 1,200 baud). Each frame of `bits` bits (1 to 32) is pushed in the low
/// bits of a word. Each bit is read in its second half, 3/4 of a bit
/// after the start of the bit, counted from the start bit's falling edge:
/// the sender's bit rate must be within the margin of a quarter bit over
/// the frame, 1 % for 25 bits (DALI senders keep 0.1 %). A frame cut short
/// is completed by the idle line (ones) and pushed.
#[program(shift(autopush, in_right = false, push_threshold = bits), timing(steps = [2 * half_steps, 7 * half_steps / 2], after_wait = [7 * half_steps / 2]))]
pub fn rx(half_steps: u8, bits: u8) {
    assert!(
        half_steps.is_multiple_of(2) && (4..=16).contains(&half_steps),
        "dali::rx: half bits of 4 to 16 steps, even"
    );
    assert!((1..=32).contains(&bits), "dali::rx: 1 to 32 bits");
    let h = half_steps;
    // From the falling edge to the second half of the first data bit: 3.5
    // half bits.
    let to_first = 7 * h / 2 - 3;
    loop {
        wait(pin(0) == 0);
        #[delay(to_first / 2)]
        x = bits - 1;
        nop().delay(to_first - to_first / 2);
        for _ in 0..=x {
            shift_in(pins, 1).delay(2 * h - 2);
        }
        wait(pin(0) == 1);
    }
}

/// A forward frame: address byte then opcode.
pub const fn forward(address: u8, opcode: u8) -> u32 {
    ((address as u32) << 8 | opcode as u32) << 16
}

/// The address byte of short address `a` (0 to 63), for a direct arc
/// power level (`arc` true) or a command.
pub const fn short_address(a: u8, arc: bool) -> u8 {
    (a & 0x3F) << 1 | !arc as u8
}

/// The address byte of group `g` (0 to 15).
pub const fn group_address(g: u8, arc: bool) -> u8 {
    0x80 | (g & 0x0F) << 1 | !arc as u8
}

/// The broadcast address byte.
pub const fn broadcast(arc: bool) -> u8 {
    0xFE | !arc as u8
}
