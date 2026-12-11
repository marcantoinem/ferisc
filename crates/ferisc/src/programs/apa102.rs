//! APA102, SK9822 and HD107 addressable LEDs: a two-wire SPI-like chain
//! (data and clock, no latch) driven by [`spi::master`](super::spi::master)
//! with 32-bit frames, up to 20 MHz (`low_steps` and `high_steps` 2 at
//! `CLKDIV` 0 give 15 MHz). A start frame of 32 zeros, one frame per LED
//! (0b111, 5-bit global brightness, blue, green, red), and an end frame of
//! at least `n / 2` more clock edges.

/// The words of an update of `leds` (red, green, blue, brightness 0 to
/// 31), start and end frames included.
pub fn frames(leds: &[(u8, u8, u8, u8)]) -> Vec<u32> {
    let mut words = vec![0u32];
    for &(r, g, b, brightness) in leds {
        words.push(0xE000_0000 | u32::from(brightness & 31) << 24 | u32::from(b) << 16 | u32::from(g) << 8 | u32::from(r));
    }
    // n / 2 edges: one 32-bit end frame per 64 LEDs (SK9822 wants zeros).
    words.extend(std::iter::repeat_n(0, leds.len().div_ceil(64).max(1)));
    words
}
