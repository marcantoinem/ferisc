//! Sega Maple Bus (Dreamcast controllers, memory units and their
//! clones): two lines, SDCKA and SDCKB, that take turns as clock and data.
//! A bit is read when one line falls, from the other: SDCKA falls with the
//! bit on SDCKB, then SDCKB falls with the next bit on SDCKA, so each edge
//! carries a bit. A frame starts with SDCKA low while SDCKB pulses low four
//! times, and ends with SDCKB low while SDCKA pulses low twice.
//!
//! A frame is a header word (command, recipient, sender, length in words),
//! `length` data words and a checksum byte, the XOR of all the others; the
//! bytes go most significant bit first, a word's last byte first.

use crate::prelude::*;

/// Host transmitter: SET pins SDCKA (first) and SDCKB, both idle high.
/// Each line holds a level for `phase_steps` steps (5 to 31) before the
/// other changes: a bit every `phase_steps` steps (2 Mbit/s at 60 MHz:
/// `phase_steps` 30 with `CLKDIV` 0, or 5 at `CLKDIV` 5).
///
/// The host queues [`frame`]: a word with the number of bits, then the
/// bits, most significant first. A word starts each frame, so a frame's
/// last word may be partial. Drive both lines high
/// (`set(pins, 3)`) before enabling. Replies from the device need a
/// receiver (not here): the bus is turned around after the end pattern.
#[program(set_count = 2, shift(autopull, out_right = false, pull_threshold = 32), timing(steps = [phase_steps, phase_steps + 4]))]
pub fn host_tx(phase_steps: u8) {
    assert!((5..=31).contains(&phase_steps), "maple::host_tx: phases of 5 to 31 steps");
    let p = phase_steps;
    loop {
        pull();
        shift_out(y, 32);
        // Start once the first bits are in.
        pull();
        // Start pattern: SDCKA low, SDCKB pulses low 4 times, SDCKA high.
        x = 3;
        set(pins, 0b10).delay(p - 1);
        for _ in 0..=x {
            set(pins, 0b00).delay(p - 1);
            set(pins, 0b10).delay(p - 2);
        }
        set(pins, 0b11).delay(p - 3);
        // Bit pairs: SDCKA falls with the bit on SDCKB, then SDCKB falls
        // with the next bit on SDCKA. A line that has just fallen as clock
        // then carries data, so it only ever rises or stays low: the only
        // falling edges are the clocks.
        for _ in 0..=y {
            shift_out(x, 1);
            if x == 0 {
                set(pins, 0b01).delay(p - 1);
                set(pins, 0b00).delay(p - 3);
            } else {
                set(pins, 0b11).delay(p - 1);
                set(pins, 0b10).delay(p - 4);
            }
            shift_out(x, 1);
            if x == 0 {
                set(pins, 0b10).delay(p - 1);
                set(pins, 0b00).delay(p - 4);
            } else {
                set(pins, 0b11).delay(p - 1);
                set(pins, 0b01).delay(p - 5);
            }
        }
        nop().delay(1);
        // End pattern: SDCKB low, SDCKA pulses low twice, both high.
        set(pins, 0b01).delay(p - 1);
        set(pins, 0b00).delay(p - 1);
        set(pins, 0b01).delay(p - 1);
        set(pins, 0b00).delay(p - 1);
        set(pins, 0b01).delay(p - 1);
        set(pins, 0b11).delay(p - 1);
    }
}

/// Maple command codes.
pub mod command {
    pub const DEVICE_INFO_REQUEST: u8 = 0x01;
    pub const DEVICE_INFO: u8 = 0x05;
    pub const GET_CONDITION: u8 = 0x09;
    pub const BLOCK_WRITE: u8 = 0x0C;
    pub const SET_CONDITION: u8 = 0x0E;
}

/// The bytes of a frame on the wire: the header word, the data words, a
/// word's bytes last first, then the checksum.
pub fn frame_bytes(command: u8, recipient: u8, sender: u8, data: &[u32]) -> Vec<u8> {
    assert!(data.len() < 256, "maple: at most 255 data words");
    let header = u32::from(command) | u32::from(recipient) << 8 | u32::from(sender) << 16 | (data.len() as u32) << 24;
    let mut bytes: Vec<u8> = [header].iter().chain(data).flat_map(|w| w.to_be_bytes()).collect();
    bytes.push(bytes.iter().fold(0, |c, b| c ^ b));
    bytes
}

/// The words for [`host_tx`]: the number of bit pairs minus one, then the
/// bytes of [`frame_bytes`], packed most significant first.
pub fn frame(command: u8, recipient: u8, sender: u8, data: &[u32]) -> Vec<u32> {
    let bytes = frame_bytes(command, recipient, sender, data);
    let mut words = vec![(bytes.len() * 4 - 1) as u32];
    words.extend(bytes.chunks(4).map(|c| c.iter().enumerate().fold(0u32, |w, (i, &b)| w | u32::from(b) << (24 - 8 * i))));
    words
}
