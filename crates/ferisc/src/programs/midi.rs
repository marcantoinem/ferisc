//! MIDI 1.0: a 31,250 baud 8N1 current loop (or 3.3 V TRS / USB-less
//! serial). [`uart::tx`](super::uart::tx) sends it and
//! [`uart::rx`](super::uart::rx) receives it at 8 steps per bit:
//! [`step_hz`] is 250 kHz, `CLKDIV` 239 at 60 MHz (exact). These helpers
//! build the messages, one byte per word.

/// Step rate for 8 steps per bit.
pub const fn step_hz() -> u64 {
    31_250 * 8
}

/// Note on, `channel` 0 to 15.
pub const fn note_on(channel: u8, note: u8, velocity: u8) -> [u32; 3] {
    [0x90 | (channel & 15) as u32, (note & 0x7F) as u32, (velocity & 0x7F) as u32]
}

/// Note off.
pub const fn note_off(channel: u8, note: u8, velocity: u8) -> [u32; 3] {
    [0x80 | (channel & 15) as u32, (note & 0x7F) as u32, (velocity & 0x7F) as u32]
}

/// Control change.
pub const fn control_change(channel: u8, control: u8, value: u8) -> [u32; 3] {
    [0xB0 | (channel & 15) as u32, (control & 0x7F) as u32, (value & 0x7F) as u32]
}

/// Program change.
pub const fn program_change(channel: u8, program: u8) -> [u32; 2] {
    [0xC0 | (channel & 15) as u32, (program & 0x7F) as u32]
}

/// Pitch bend, `value` 0 to 16,383 (8,192 = centre).
pub const fn pitch_bend(channel: u8, value: u16) -> [u32; 3] {
    [0xE0 | (channel & 15) as u32, (value & 0x7F) as u32, (value >> 7 & 0x7F) as u32]
}

/// A parsed channel message: (status, data bytes), from received bytes
/// with running status (a data byte repeats the last status).
pub fn parse(bytes: &[u8]) -> Vec<(u8, Vec<u8>)> {
    let mut out = Vec::new();
    let mut status = 0u8;
    let mut data = Vec::new();
    for &b in bytes {
        if b >= 0xF8 {
            out.push((b, Vec::new())); // real-time message, anywhere
            continue;
        }
        if b & 0x80 != 0 {
            status = b;
            data.clear();
        } else if status != 0 {
            data.push(b);
        }
        let need = match status & 0xF0 {
            0xC0 | 0xD0 => 1,
            0x80..=0xE0 => 2,
            _ => 0,
        };
        if need > 0 && data.len() == need {
            out.push((status, std::mem::take(&mut data)));
        }
    }
    out
}
