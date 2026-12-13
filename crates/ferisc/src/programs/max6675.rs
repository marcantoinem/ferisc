//! MAX6675 K-type thermocouple converter (0 to 1024 C in 0.25 C steps):
//! read with [`spi::master_mode`](super::spi::master_mode) in mode 0 (the
//! chip shifts out as SCK falls, it is read as SCK rises), 16 bits, SCK up
//! to 4.3 MHz, CS by the host. D15 is 0, D14 to D3 the
//! temperature, D2 high when the thermocouple is open.

/// The temperature in quarter degrees, or `None` with an open
/// thermocouple.
pub fn quarter_degrees(word: u32) -> Option<u16> {
    let w = word as u16;
    (w & 4 == 0).then_some(w >> 3 & 0xFFF)
}

/// The word the chip sends for `quarter_degrees` (or an open
/// thermocouple).
pub fn encode(quarter_degrees: Option<u16>) -> u16 {
    match quarter_degrees {
        Some(q) => (q & 0xFFF) << 3,
        None => 4,
    }
}
