//! PlayStation (PS1, PS2) controllers on [`spi::master_mode`](super::spi::master_mode)
//! in mode 3, bytes least significant bit first (the host reverses them),
//! about 250 kHz; ATT is the device select, ACK can be ignored with a
//! pause between bytes.

/// Reverses the bits of a byte (the controller is LSB first; the SPI
/// program sends MSB first).
pub const fn reverse(b: u8) -> u8 {
    b.reverse_bits()
}

/// The 5 words (frames of 8 bits) of a poll of a digital controller: 0x01
/// (start), 0x42 (read), then 3 bytes of 0.
pub fn poll() -> Vec<u32> {
    [0x01u8, 0x42, 0x00, 0x00, 0x00].iter().map(|&b| u32::from(reverse(b)) << 24).collect()
}

/// The answer bytes, from the 5 words the SPI program returned.
pub fn bytes(words: &[u32]) -> Vec<u8> {
    words.iter().map(|&w| reverse(w as u8)).collect()
}

/// The buttons of a poll's answer: `Some` (bit set: pressed; Select, L3,
/// R3, Start, Up, Right, Down, Left, L2, R2, L1, R1, Triangle, Circle,
/// Cross, Square from bit 0) when it is a digital controller's (0x41, 0x5A).
pub fn buttons(answer: &[u8]) -> Option<u16> {
    (answer.len() == 5 && answer[1] == 0x41 && answer[2] == 0x5A).then(|| !u16::from_le_bytes([answer[3], answer[4]]))
}
