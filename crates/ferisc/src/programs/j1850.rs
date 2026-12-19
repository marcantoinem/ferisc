//! SAE J1850 VPW (variable pulse width, 10.4 kbit/s): the GM and Chrysler
//! OBD-II bus. Each bit is one symbol, and the line changes level at every
//! symbol: the first symbol after the start of frame is passive (low),
//! the next active (high), and so on. A short symbol is 64 us and a long one
//! 128 us: a 1 is a long passive or a short active symbol, a 0 a short
//! passive or a long active one. A frame is a start of frame (active,
//! 200 us), bytes most significant bit first, the last one a CRC-8
//! ([`crc8`]), then an end of data (passive, 200 us), and at least
//! 280 us of idle line (end of frame) before the next one.
//!
//! Both programs count in steps of 4 us (`CLKDIV` 239 at 60 MHz). With
//! steps of 1 us (`CLKDIV` 59) they run the 4x mode (41.6 kbit/s) used for
//! reflashing. The pins go to a J1850 transceiver: active is high.

use crate::prelude::*;

/// Transmitter: the OUT and SET pin drives the transceiver's TX (high =
/// active). The host queues the number of bytes × 4 minus one (bit pairs
/// minus one), then the bits, first bit at the top of each word, CRC
/// included: [`frame`] builds the words. The program sends the start of
/// frame and the symbols, then keeps the line passive for 312 us (end of
/// data, end of frame and separation) before the next frame. It does not
/// arbitrate: it is the only transmitter, or the host checks the bus with
/// [`rx`].
#[program(out_count = 1, set_count = 1, shift(autopull, out_right = false), timing(steps = [16, 32, 50, 78]))]
pub fn tx() {
    loop {
        pull(); // the count word; drops what the previous frame left
        shift_out(x, 32);
        // Start of frame: 50 steps active.
        set(pins, 1).delay(31);
        nop().delay(17);
        for _ in 0..=x {
            // Passive symbol: 16 steps, 32 for a 1.
            set(pins, 0).delay(13);
            shift_out(y, 1);
            if y != 0 {
                nop().delay(15);
            }
            // Active symbol: 16 steps for a 1, 32 for a 0.
            set(pins, 1).delay(11);
            shift_out(y, 1);
            if y == 0 {
                nop().delay(16);
            }
        }
        // End of data, end of frame, separation: 78 steps passive.
        set(pins, 0).delay(31);
        nop().delay(31);
        nop().delay(11);
    }
}

/// Receiver: the IN pin is the transceiver's RX (high = active). It waits
/// for a start of frame (active for 33 steps or more: 132 us, longer than
/// a long data symbol), then classes each symbol by its length (short up
/// to 96 us) and level. It returns one word per byte (the byte in bits 7
/// to 0), then the word `0xFFFF_FFFF` at the end of data (passive for
/// 164 us or more); a last byte cut short is dropped. [`decode`]
/// gives the bytes and checks the CRC. Shorter active pulses between
/// frames are ignored.
#[program(wait_timeout, shift(autopush, in_right = false, push_threshold = 8), timing(steps = []))]
pub fn rx() {
    osr = !null; // ones, shifted in for the 1 bits (runs once)
    'frame: loop {
        // Idle for as long as it takes. `jmp x--` is the test for x != 0
        // (x is not used after).
        loop {
            x = 31;
            wait(pin(0) == 1);
            if dec(x) {
                break;
            }
        }
        // Start of frame: active for 33 steps or more, then to its end
        // (2^32 steps is a bound that never comes).
        x = 31;
        wait(pin(0) == 0);
        if dec(x) {
            continue 'frame;
        }
        x = !null;
        wait(pin(0) == 0).delay(2);
        // Every symbol's wait starts 5 steps after the edge that starts the
        // symbol (the delays even out the paths): short up to 24 steps
        // (96 us), the end of data from 41 steps (164 us).
        loop {
            // Passive symbol: short is a 0, long a 1, longer still the end
            // of data.
            x = 18;
            wait(pin(0) == 1);
            if x == 0 {
                x = 14;
                wait(pin(0) == 1);
                if x == 0 {
                    break;
                }
                shift_in(osr, 1).delay(1);
            } else {
                shift_in(null, 1);
            }
            // Active symbol: short is a 1, long a 0.
            x = 18;
            wait(pin(0) == 0);
            if x == 0 {
                shift_in(null, 1);
                x = !null;
                wait(pin(0) == 0).delay(2);
            } else {
                shift_in(osr, 1);
            }
        }
        isr = !null; // end of data
        push();
    }
}

/// The words [`tx`] takes for a message (header and data bytes): the count
/// word, then the bytes and their CRC-8, first byte at the top.
pub fn frame(message: &[u8]) -> Vec<u32> {
    assert!(!message.is_empty(), "j1850::frame: at least one byte");
    let bytes: Vec<u8> = message.iter().copied().chain([crc8(message)]).collect();
    let mut words = vec![4 * bytes.len() as u32 - 1];
    words.extend(bytes.chunks(4).map(|c| {
        c.iter().enumerate().fold(0u32, |w, (i, &b)| w | u32::from(b) << (24 - 8 * i))
    }));
    words
}

/// What is wrong with a frame from [`rx`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    /// No end of data word.
    Unfinished,
    /// The CRC-8 does not match; the bytes received.
    Crc(Vec<u8>),
}

/// The message (header and data, without the CRC) of the first frame in
/// words from [`rx`], and how many words it took.
pub fn decode(words: &[u32]) -> Result<(Vec<u8>, usize), FrameError> {
    let end = words.iter().position(|&w| w == 0xFFFF_FFFF).ok_or(FrameError::Unfinished)?;
    let bytes: Vec<u8> = words[..end].iter().map(|&w| w as u8).collect();
    match bytes.split_last() {
        Some((&crc, message)) if crc8(message) == crc => Ok((message.to_vec(), end + 1)),
        _ => Err(FrameError::Crc(bytes)),
    }
}

/// CRC-8 of SAE J1850 (polynomial 0x1D, start 0xFF, result inverted) over
/// the header and data bytes: the last byte of a frame.
pub fn crc8(bytes: &[u8]) -> u8 {
    let mut crc: u8 = 0xFF;
    for &byte in bytes {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { crc << 1 ^ 0x1D } else { crc << 1 };
        }
    }
    !crc
}
