//! MAX7219 and MAX7221 LED drivers (8 digits of seven segments, or an 8x8
//! matrix): 16-bit words shifted in most significant first and latched
//! by a rising edge of LOAD (CS), exactly the 74HC595 pattern of
//! [`shift_register::out`](super::shift_register::out) with 16 bits (or
//! 16 times the number of chained drivers). Up to 10 MHz: `CLKDIV` 2.

/// Register addresses.
pub const DIGIT0: u8 = 0x01;
pub const DECODE_MODE: u8 = 0x09;
pub const INTENSITY: u8 = 0x0A;
pub const SCAN_LIMIT: u8 = 0x0B;
pub const SHUTDOWN: u8 = 0x0C;
pub const DISPLAY_TEST: u8 = 0x0F;

/// A word for `shift_register::out(16)`: `value` into register `address`,
/// at the top.
pub const fn write(address: u8, value: u8) -> u32 {
    ((address as u32) << 8 | value as u32) << 16
}

/// Start-up: no test mode, 8 digits, code B decoding (`decode` true, for
/// digits) or raw segments, `intensity` 0 to 15, then normal operation.
pub fn init(decode: bool, intensity: u8) -> [u32; 5] {
    [
        write(DISPLAY_TEST, 0),
        write(SCAN_LIMIT, 7),
        write(DECODE_MODE, if decode { 0xFF } else { 0 }),
        write(INTENSITY, intensity & 15),
        write(SHUTDOWN, 1),
    ]
}

/// The words that show `digits` (code B values, 0 to 15) on digits 0 and
/// up.
pub fn digits(digits: &[u8]) -> Vec<u32> {
    digits.iter().enumerate().map(|(i, &d)| write(DIGIT0 + i as u8, d)).collect()
}
