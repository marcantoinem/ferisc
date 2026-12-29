//! updi: Microchip UPDI programmer (see TASKS.md).
//!
//! UPDI is GPIO 0, open drain: the program only ever writes the pin
//! direction (1 pulls the line low, 0 releases it to the pull-up); the output
//! value stays 0 (`init`). A step is 0.5 us (30 system clocks), a bit 20 steps
//! (10 us, 100 kbit/s exactly).
//!
//! Host words (`command` builds them), kind in the low bits:
//!
//! - `...1`: send one frame. Bits 12:1 are the 12 directions of the frame,
//!   first bit lowest: start, 8 data bits, even parity, 2 stop bits, each
//!   the inverse of the line level.
//! - `..10`: BREAK. Bits 31:2 = n: the line is pulled low for 20 + 20 (n + 1)
//!   steps (n = 98: 1 ms), then released for at least 64 steps (32 us).
//! - `..00`: receive one byte. Bits 31:2 = n: wait at most n steps for the
//!   start bit, then sample the 11 bits after it (data, parity, stops) in the middle of each bit and
//!   push them (bits 31:21 of the RX word, first bit lowest); push 0 if no
//!   start bit came. The program then keeps the line released for 1.5 more
//!   bits, so the device's second stop bit is over before anything is sent.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// 30 system clocks a step: 0.5 us at 60 MHz, 20 steps a bit.
pub const CLKDIV: u32 = 29;

/// Everything on GPIO 0.
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, side_base: 0, in_base: 0, jmp_pin: 0 }
}

#[program(
    out_count = 1,
    set_count = 1,
    wait_timeout,
    shift(out_right = true, in_right = true),
    timing(steps = [20, 25, 27, 30, 32, 34, 40, 41, 43, 69, 71], after_wait = [30, 41, 43], data_dependent),
)]
fn updi_host() {
    loop {
        pull();
        shift_out(y, 1);
        if y != 0 {
            // One frame, 20 steps a bit.
            y = 11;
            for _ in 0..=y {
                shift_out(pindirs, 1).delay(18);
            }
        } else {
            shift_out(y, 1);
            shift_out(x, 30);
            if y != 0 {
                // BREAK: low for 20 + 20 (x + 1) steps.
                set(pindirs, 1).delay(19);
                for _ in 0..=x {
                    nop().delay(18);
                }
                set(pindirs, 0).delay(31); // then high for at least 64 steps
                nop().delay(31);
            } else {
                // Receive a byte: X bounds the wait for its start bit.
                wait(pin(0) == 0).delay(27);
                if x != 0 {
                    // First sample 30 steps after the start edge was seen:
                    // the middle of the first data bit.
                    y = 10;
                    for _ in 0..=y {
                        shift_in(pins, 1).delay(18);
                    }
                } else {
                    isr = null;
                }
                push().delay(6);
            }
        }
    }
}

/// The program, built.
pub fn program() -> Program {
    updi_host()
}

/// The line released, its output value 0.
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}

/// Steps the program waits for the start bit of each received byte: 200 bit
/// times (the device starts within 128).
const RECEIVE_TIMEOUT: u32 = 200 * 20;
/// The BREAK word's n: 20 + 20 x 99 = 2000 steps, 1 ms low.
const BREAK_LOOPS: u32 = 98;

fn frame_word(byte: u8) -> u32 {
    let parity = byte.count_ones() & 1;
    // Line levels, first bit lowest: start 0, data, parity, stop 1, stop 1.
    let levels = u32::from(byte) << 1 | parity << 9 | 0b11 << 10;
    let dirs = !levels & 0xFFF; // pull low where the level is 0
    dirs << 1 | 1
}

/// The words of one command: a BREAK if asked, then `bytes`, then the
/// reception of `receive` bytes (0 to 4).
pub fn command(break_first: bool, bytes: &[u8], receive: usize) -> Vec<u32> {
    let mut words = Vec::new();
    if break_first {
        words.push(BREAK_LOOPS << 2 | 0b10);
    }
    words.extend(bytes.iter().map(|&b| frame_word(b)));
    words.extend((0..receive).map(|_| RECEIVE_TIMEOUT << 2));
    words
}

/// The bytes received by a command, one per RX word: `None` when the parity
/// bit or a stop bit was wrong, or when no byte came.
pub fn received(rx: &[u32]) -> Vec<Option<u8>> {
    rx.iter()
        .map(|&word| {
            if word == 0 {
                return None;
            }
            // Samples, first lowest: 8 data bits, parity, two stop bits.
            let bits = word >> 21;
            let data = bits as u8;
            let parity = (bits >> 8) & 1;
            let stops = (bits >> 9) & 0b11;
            if stops == 0b11 && (data.count_ones() + parity).is_multiple_of(2) {
                Some(data)
            } else {
                None
            }
        })
        .collect()
}
