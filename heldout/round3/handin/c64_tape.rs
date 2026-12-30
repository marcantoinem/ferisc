//! c64_tape: Commodore 64 tape encoder on output GPIO 8.
//!
//! One step is 8 us (480 clocks). A pulse is low for half its length then
//! high for the other half: S = 22 + 22 steps (352 us), M = 32 + 32
//! (512 us), L = 42 + 42 (672 us), exactly.
//!
//! Word format: 16 pulse codes of 2 bits per word, the first in the low
//! bits: 1 = S, 2 = M, 3 = L, 0 = nothing (padding, only at the end of a
//! block). OSR refills by autopull; on an empty FIFO the program stalls
//! with the line high, between pulses.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// 480 clocks a step: 8 us.
pub const CLKDIV: u32 = 479;

/// SET group: output GPIO 8.
pub fn pins() -> Pins {
    Pins { out_base: 8, set_base: 8, side_base: 8, in_base: 8, jmp_pin: 8 }
}

/// The program, built.
pub fn program() -> Program {
    tape_tx()
}

/// The line idles high: drive it high before the program starts.
pub fn init() -> Vec<u16> {
    vec![ferisc::instr!(set(pins, 1))]
}

const S: u8 = 1;
const M: u8 = 2;
const L: u8 = 3;

/// Leader pulses written before each block.
const LEADER: usize = 80;

fn push_byte(pulses: &mut Vec<u8>, byte: u8) {
    pulses.extend([L, M]);
    let mut parity = 1u8;
    for i in 0..8 {
        let bit = byte >> i & 1;
        parity ^= bit;
        push_bit(pulses, bit);
    }
    push_bit(pulses, parity);
}

fn push_bit(pulses: &mut Vec<u8>, bit: u8) {
    if bit == 0 {
        pulses.extend([S, M]);
    } else {
        pulses.extend([M, S]);
    }
}

/// Pulse codes into words, 16 per word, the first in the low bits; the
/// last word is padded with 0 (no pulse).
fn pack(pulses: &[u8]) -> Vec<u32> {
    pulses
        .chunks(16)
        .map(|c| c.iter().enumerate().fold(0u32, |w, (i, &p)| w | u32::from(p) << (2 * i)))
        .collect()
}

/// The words that write one block: leader, countdown 0x89..0x81, data,
/// checksum (XOR of the data), end-of-data marker.
pub fn block(data: &[u8]) -> Vec<u32> {
    let mut pulses = vec![S; LEADER];
    for c in (0x81..=0x89u8).rev() {
        push_byte(&mut pulses, c);
    }
    let mut check = 0u8;
    for &b in data {
        push_byte(&mut pulses, b);
        check ^= b;
    }
    push_byte(&mut pulses, check);
    pulses.extend([L, S]);
    pack(&pulses)
}

/// The pulse writer. Y = 2 tells M apart, then Y = 1 tells S from L.
#[program(
    set_count = 1,
    shift(autopull, out_right = true, pull_threshold = 32),
    timing(steps = [22, 32, 42], data_dependent)
)]
fn tape_tx() {
    loop {
        y = 2;
        shift_out(x, 2);
        if x == 0 {
            continue;
        }
        set(pins, 0).delay(18); // falling edge
        if x == y {
            // M: low 32, high 32
            nop().delay(11);
            set(pins, 1).delay(27);
        } else {
            y = 1;
            if x == y {
                // S: low 22, high 22
                set(pins, 1).delay(17);
            } else {
                // L: low 42, high 42
                nop().delay(19);
                set(pins, 1).delay(31);
                nop().delay(6);
            }
        }
    }
}
