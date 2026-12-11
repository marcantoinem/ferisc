//! TM1637 (and TM1650-like) LED display drivers: 4 to 6 seven-segment
//! digits and a key scan over two wires, CLK and DIO. The bus is I2C-like
//! (start, bytes with an ACK, stop) but without addresses and least
//! significant bit first, so [`i2c::controller`](super::i2c::controller)
//! drives it: these helpers build its words, bytes bit reversed. DIO and
//! CLK on GPIO 0 to 7 in a row, with pull-ups (the TM1637 boards have
//! them). The TM1637 runs up to about 250 kHz: `quarter` 2 at `CLKDIV`
//! 59 (100 kHz) is safe.

use super::i2c;

/// Segments `gfedcba` of the hexadecimal digits.
pub const DIGITS: [u8; 16] = [
    0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F, 0x77, 0x7C, 0x39, 0x5E, 0x79, 0x71,
];

/// One command of bytes between a start and a stop, LSB first on the wire.
pub fn command(bytes: &[u8]) -> Vec<u32> {
    let n = bytes.len();
    bytes
        .iter()
        .enumerate()
        .map(|(i, &b)| i2c::write(i == 0, b.reverse_bits(), i + 1 == n))
        .collect()
}

/// Shows `segments` from digit 0 (address auto increment), then turns the
/// display on with `brightness` (0 to 7).
pub fn display(segments: &[u8], brightness: u8) -> Vec<u32> {
    let mut words = command(&[0x40]);
    let mut data = vec![0xC0];
    data.extend_from_slice(segments);
    words.extend(command(&data));
    words.extend(command(&[0x88 | (brightness & 7)]));
    words
}

/// The segments of `value` in hexadecimal on `digits` digits, most
/// significant on digit 0.
pub fn hex(value: u32, digits: usize) -> Vec<u8> {
    (0..digits).rev().map(|i| DIGITS[(value >> (4 * i) & 15) as usize]).collect()
}
