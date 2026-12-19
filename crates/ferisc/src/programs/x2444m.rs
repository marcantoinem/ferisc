//! Xicor X2444 nonvolatile static RAM (16 words of 16 bits, each backed by
//! EEPROM): 8-bit instructions `1 A3 A2 A1 A0 I2 I1 I0` with chip select
//! active high, a 16-bit word after WRITE and READ. Words for
//! [`microwire::master`](super::microwire::master), which drives SK, CS
//! and DI and reads DO.

use super::microwire;

/// Reset the write enable latch.
pub const WRDS: u8 = 0x80;
/// Store the RAM into the EEPROM.
pub const STO: u8 = 0x81;
/// Enter the low power mode.
pub const SLEEP: u8 = 0x82;
/// Set the write enable latch.
pub const WREN: u8 = 0x84;
/// Recall the EEPROM into the RAM (also sets the write enable latch off).
pub const RCL: u8 = 0x85;

/// A one-byte instruction.
pub const fn command(instruction: u8) -> u32 {
    microwire::word(8, instruction as u32)
}

/// Write `value` to RAM word `address` (0 to 15).
pub const fn write(address: u8, value: u16) -> u32 {
    microwire::word(24, (0x83 | (address as u32 & 15) << 3) << 16 | value as u32)
}

/// Read RAM word `address` (0 to 15): the word comes back at the bottom.
pub const fn read(address: u8) -> u32 {
    microwire::word(24, (0x86 | (address as u32 & 15) << 3) << 16)
}
