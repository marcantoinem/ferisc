//! LIN (ISO 17987): the single-wire bus of car body electronics, a UART
//! line (8N1, LSB first, 1 to 20 kbaud) through a LIN transceiver. A frame
//! header is a break (13 or more dominant bits), a delimiter, the sync
//! byte 0x55 and the protected identifier; the response is 1 to 8 data
//! bytes and a checksum, sent by the commander or by a responder.

use crate::prelude::*;

/// Transmitter, for the commander and for responders: the OUT and SET pin
/// drives the transceiver's TXD. `steps_per_bit` steps per bit (2 to 33).
/// Each word is a UART frame of any length: the number of data bits minus
/// one in bits 0 to 4, the data (least significant first) above them, then
/// a stop bit. [`byte`] is a data byte and [`BREAK`] the break and its
/// delimiter: 13 dominant bits (start and 12 zeros) and one recessive bit.
/// Drive the line high (`set(pins, 1)`) before enabling. To receive, run
/// [`uart::rx`](super::uart::rx) on the transceiver's RXD: the break comes
/// as a framing error IRQ, then the sync byte and the rest as bytes.
#[program(out_count = 1, set_count = 1, timing(steps = [steps_per_bit]))]
pub fn tx(steps_per_bit: u8) {
    assert!((2..=33).contains(&steps_per_bit), "lin::tx: 2 to 33 steps per bit");
    let hold = steps_per_bit - 2;
    loop {
        pull();
        // Start bit: this instruction, its delay and the length.
        set(pins, 0).delay(hold);
        shift_out(x, 5);
        for _ in 0..=x {
            shift_out(pins, 1).delay(hold);
        }
        set(pins, 1).delay(hold);
    }
}

/// A word for [`tx`]: one byte.
pub const fn byte(b: u8) -> u32 {
    (b as u32) << 5 | 7
}

/// A word for [`tx`]: the break (start bit and 12 zero bits) and the
/// delimiter (the stop bit).
pub const BREAK: u32 = 11;

/// The protected identifier of frame `id` (0 to 63): the id and its two
/// parity bits.
pub const fn pid(id: u8) -> u8 {
    let p0 = (id ^ id >> 1 ^ id >> 2 ^ id >> 4) & 1;
    let p1 = !(id >> 1 ^ id >> 3 ^ id >> 4 ^ id >> 5) & 1;
    id & 0x3F | p0 << 6 | p1 << 7
}

/// The checksum of a response: the inverted sum with carry of the data
/// bytes, and of the protected identifier too for the enhanced checksum of
/// LIN 2.
pub fn checksum(pid: u8, data: &[u8], enhanced: bool) -> u8 {
    let first = if enhanced { u16::from(pid) } else { 0 };
    let sum = data.iter().fold(first, |s, &b| {
        let s = s + u16::from(b);
        if s > 0xFF { s - 0xFF } else { s }
    });
    !(sum as u8)
}

/// The words of a frame header: break, sync byte, protected identifier.
pub const fn header(id: u8) -> [u32; 3] {
    [BREAK, byte(0x55), byte(pid(id))]
}

/// The words of a response: the data bytes and the enhanced checksum.
pub fn response(id: u8, data: &[u8]) -> Vec<u32> {
    let check = checksum(pid(id), data, true);
    data.iter().chain([&check]).map(|&b| byte(b)).collect()
}
