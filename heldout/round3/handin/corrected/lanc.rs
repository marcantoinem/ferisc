//! lanc: your hand-in (see TASKS.md).
//!
//! Sony LANC controller on GPIO 0 (open drain, pull-up on the board). Steps
//! of 1 us (`CLKDIV` 59 at 60 MHz). The output value of GPIO 0 stays 0; the
//! line is pulled low by making it an output (`pindirs`).
//!
//! - Frame sync: the line high for about 2.1 ms without a break can only be
//!   the gap after byte 7 (at least 5 ms; inside a frame the line is high
//!   for at most 8 bits + 400 us, about 1.23 ms). Found at every frame.
//! - In the gap the program polls the TX FIFO and the line: a word taken
//!   before the next start bit is written in that frame; a start bit with
//!   no word means a frame without command, and the program goes back to
//!   look for the next gap.
//! - Bytes 0 and 1 are timed from the end of their start bit (the rising
//!   edge the camera makes; nobody else pulls then), with data bits of
//!   104 us: a 1 bit pulls the line low from 4 us after the bit starts to
//!   4 us before it ends (a 0 bit leaves it released).
//! - The camera's bytes 2 to 7 are timed from the falling edge of their
//!   start bit (a 1 in bit 0 merges with the start bit, so its end is not
//!   visible): bytes 2 and 3 are skipped; bytes 4 to 7 are sampled in the
//!   middle of each bit, 156 + 104 k us after the edge (low = 1).
//! - After byte 7 of a frame with a command, one RX word: bytes 4 to 7,
//!   byte 4 in bits 7:0.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// One step every 60 system clocks: 1 us.
pub const CLKDIV: u32 = 59;

/// Everything on GPIO 0: OUT (for `out pindirs`), SET, IN and `jmp pin`.
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, side_base: 0, in_base: 0, jmp_pin: 0 }
}

/// The controller.
#[program(
    out_count = 1,
    set_count = 1,
    shift(in_right = true, out_right = true),
    timing(steps = [2, 3, 4, 8, 96, 104, 156], after_wait = [3, 4, 156], data_dependent)
)]
fn controller() {
    'frame: loop {
        // The frame gap: the line high for 32 * (2 * 32 + 2) = 2112 steps.
        'sync: loop {
            wait(pin(0) == 1);
            y = 31;
            for _ in 0..=y {
                x = 31;
                for _ in 0..=x {
                    if !jmp_pin() {
                        continue 'sync;
                    }
                }
            }
            break 'sync;
        }
        // Until the next start bit: take a command if the host queued one.
        'gap: loop {
            if !jmp_pin() {
                // A start bit and no command: nothing to do in this frame.
                continue 'frame;
            }
            y = status;
            if y == 0 {
                break 'gap;
            }
        }
        pull();
        // Bytes 0 and 1: ours. Bit k is the 104 us from the end of the start
        // bit + 104 k; a 1 pulls the line low from +4 to +100 in its bit.
        // The line is high here (we are in the gap), so the first wait
        // cannot miss a start bit that falls right after the word was taken.
        for _ in 0..2 {
            wait(pin(0) == 0); // start bit
            wait(pin(0) == 1).delay(2); // bit 0 starts
            x = 7;
            for _ in 0..=x {
                shift_out(pindirs, 1).delay(31); // +4
                nop().delay(31);
                nop().delay(31);
                set(pindirs, 0).delay(6); // +100: released
            }
            wait(pin(0) == 1);
        }
        // The camera's bytes are timed from the FALLING edge of their start
        // bit: when data bit 0 is a 1 (low), the start bit and bit 0 make one
        // long low level, so the end of the start bit cannot be seen.
        // Bytes 2 and 3: not needed. Wait to about 880 us after the falling
        // edge (inside bit 7 for start bits of 100 to 108 us), then for the
        // line high (the end of bit 7) before looking for the next start bit.
        for _ in 0..2 {
            wait(pin(0) == 1);
            wait(pin(0) == 0);
            #[delay(21)]
            x = 25;
            for _ in 0..=x {
                nop().delay(31);
            }
        }
        // Bytes 4 to 7: bit k sampled 104 (start bit) + 104 k + 52 us after
        // the falling edge of the start bit; a low level is a 1.
        y = 3;
        for _ in 0..=y {
            wait(pin(0) == 1);
            wait(pin(0) == 0).delay(31);
            nop().delay(31);
            nop().delay(31);
            nop().delay(27);
            #[delay(31)]
            x = 7;
            for _ in 0..=x {
                shift_in(pins, 1).delay(31); // +156 + 104 k
                nop().delay(31);
                nop().delay(31);
                nop().delay(6);
            }
        }
        isr = !isr;
        push().noblock();
    }
}

/// The program, built.
pub fn program() -> Program {
    controller()
}

/// Before enabling: the line released, with output value 0 for pulling.
pub fn init() -> Vec<u16> {
    vec![instr!(set(pindirs, 0)), instr!(set(pins, 0))]
}

/// The host word: a command of two bytes, written in bytes 0 and 1 of the
/// next whole frame.
pub fn command(byte0: u8, byte1: u8) -> u32 {
    u32::from(byte0) | u32::from(byte1) << 8
}

/// Bytes 4, 5, 6 and 7 of an RX word, byte 4 first.
pub fn reply(word: u32) -> [u8; 4] {
    word.to_le_bytes()
}
