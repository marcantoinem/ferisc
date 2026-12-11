//! Microwire serial EEPROMs (93C46, 93C56, 93C66 in 16-bit organisation):
//! a start bit, a 2-bit opcode and the address, then the data; chip select
//! is active high. Frames for `spi::master_mode(0, ...)` with the address
//! width of the part (6 bits for the 93C46).

/// A read of the word at `address`: a frame of [`read_bits`] bits for
/// `spi::master_mode`, at the top of the word. The part answers a dummy 0
/// then the 16 data bits: [`data`].
pub const fn read(address: u16, address_bits: u8) -> u32 {
    frame(0b110, address, address_bits)
}

/// Bits of a read frame: 3 + address + dummy + 16.
pub const fn read_bits(address_bits: u8) -> u8 {
    3 + address_bits + 17
}

/// The word read, from the received frame.
pub const fn data(received: u32) -> u16 {
    received as u16
}

/// Write enable (EWEN): a frame of 3 + `address_bits` bits.
pub const fn write_enable(address_bits: u8) -> u32 {
    frame(0b100, 0b11 << (address_bits - 2), address_bits)
}

/// A write of `value` at `address`: 3 + `address_bits` + 16 bits. The
/// part then programs for up to 10 ms (ready when DO goes high with CS).
pub const fn write(address: u16, value: u16, address_bits: u8) -> u32 {
    frame(0b101, address, address_bits) | (value as u32) << (32 - 3 - address_bits as u32 - 16)
}

/// Bits of a write frame.
pub const fn write_bits(address_bits: u8) -> u8 {
    3 + address_bits + 16
}

const fn frame(command: u32, address: u16, address_bits: u8) -> u32 {
    let bits = 3 + address_bits as u32;
    (command << address_bits | (address as u32 & ((1 << address_bits) - 1))) << (32 - bits)
}
