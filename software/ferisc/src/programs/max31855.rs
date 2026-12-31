//! MAX31855 thermocouple converter: 32 read-only bits per conversion on
//! SPI (`spi::master_mode(0, ..., 32)`, a dummy word out, up to 5 MHz),
//! decoded by [`decode`]. The MAX6675 is the 16-bit predecessor.

/// A conversion: thermocouple and cold junction temperatures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// Thermocouple temperature in 1/4 degree Celsius.
    pub quarter_degrees: i16,
    /// Internal (cold junction) temperature in 1/16 degree Celsius.
    pub internal_sixteenths: i16,
}

/// Faults (bits 2 to 0 of the word: short to VCC, short to GND, open).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    pub short_vcc: bool,
    pub short_gnd: bool,
    pub open: bool,
}

/// The reading in a received word, or the fault it reports.
pub const fn decode(word: u32) -> Result<Reading, Fault> {
    if word >> 16 & 1 == 1 {
        return Err(Fault { short_vcc: word & 4 != 0, short_gnd: word & 2 != 0, open: word & 1 != 0 });
    }
    Ok(Reading { quarter_degrees: (word as i32 >> 18) as i16, internal_sixteenths: ((word as i32) << 16 >> 20) as i16 })
}

/// The word for a reading (a device model's side).
pub const fn encode(r: Reading) -> u32 {
    ((r.quarter_degrees as u32) & 0x3FFF) << 18 | ((r.internal_sixteenths as u32) & 0xFFF) << 4
}
