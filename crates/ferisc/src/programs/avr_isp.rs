//! AVR in-system programming (the programmer side): four-byte commands on
//! SPI mode 0, sent by [`spi::master`](super::spi::master) with 32-bit
//! frames while the target is held in reset. The target echoes each byte
//! one byte later and answers reads in the fourth byte. The host builds
//! the commands here and reads the answer at the bottom of each word.

/// Programming enable: the target echoes 0x53 in the third byte when it
/// is in sync.
pub const fn programming_enable() -> u32 {
    0xAC53_0000
}

/// Whether a [`programming_enable`] reply shows the target in sync.
pub const fn in_sync(reply: u32) -> bool {
    reply >> 8 & 0xFF == 0x53
}

/// Read signature byte `index` (0 to 2).
pub const fn read_signature(index: u8) -> u32 {
    0x3000_0000 | (index as u32 & 3) << 8
}

/// Read the low, high or extended fuse bits, or the lock bits.
pub const READ_FUSE_LOW: u32 = 0x5000_0000;
pub const READ_FUSE_HIGH: u32 = 0x5808_0000;
pub const READ_FUSE_EXTENDED: u32 = 0x5008_0000;
pub const READ_LOCK: u32 = 0x5800_0000;

/// Chip erase.
pub const fn chip_erase() -> u32 {
    0xAC80_0000
}

/// Load the low or high byte of word `address` (0 to 31) of the flash page
/// buffer.
pub const fn load_page(high: bool, address: u8, byte: u8) -> u32 {
    (if high { 0x48 } else { 0x40 }) << 24 | (address as u32 & 0x1F) << 8 | byte as u32
}

/// Write the page buffer to the flash page of word `address`.
pub const fn write_page(address: u16) -> u32 {
    0x4C << 24 | (address as u32 & 0x0FFF) << 8
}

/// Read the low or high byte of flash word `address`.
pub const fn read_flash(high: bool, address: u16) -> u32 {
    (if high { 0x28 } else { 0x20 }) << 24 | (address as u32 & 0x0FFF) << 8
}

/// Read EEPROM byte `address` (0 to 511).
pub const fn read_eeprom(address: u16) -> u32 {
    0xA0 << 24 | (address as u32 & 0x1FF) << 8
}

/// The byte a read command returned: the fourth byte of the reply.
pub const fn reply(received: u32) -> u8 {
    received as u8
}
