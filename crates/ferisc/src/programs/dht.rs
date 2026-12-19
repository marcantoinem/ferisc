//! DHT11 / DHT22 (AM2302) temperature and humidity sensors: one
//! open-drain data line with a pull-up.

use crate::prelude::*;

/// Reads the sensor once for each word the host queues (any value). The
/// line is the SET pin and the IN pin, on GPIO 0 to 7 (they alone have a
/// direction); before enabling, the host runs `set(pins, 0)` and
/// `set(pindirs, 0)`, so the program drives the line low by making it an
/// output. Steps of 1 us (`CLKDIV` 59 at 60 MHz).
///
/// The program pulls the line low for about `start_ms` ms (1 to 32: 18 for
/// a DHT11, 1 for a DHT22), releases it, skips the sensor's response, then
/// reads 40 bits: each is 50 us low then high for 26 to 28 us (0) or 70 us
/// (1), read 41 us after the line rises. They come back as two words of 20
/// bits, which [`decode`] checks. With no sensor the program waits for one.
#[program(set_count = 1, shift(autopush, in_right = false, push_threshold = 20), timing(steps = [3, 36, 41], after_wait = [3, 41], data_dependent))]
pub fn read(start_ms: u8) {
    assert!((1..=32).contains(&start_ms), "dht::read: start pulse of 1 to 32 ms");
    loop {
        pull();
        set(pindirs, 1);
        y = start_ms - 1;
        for _ in 0..=y {
            x = 31;
            for _ in 0..=x {
                nop().delay(30);
            }
        }
        set(pindirs, 0);
        // Response: 80 us low, 80 us high, then the first bit's low time.
        wait(pin(0) == 0);
        wait(pin(0) == 1);
        wait(pin(0) == 0);
        for _ in 0..2 {
            y = 19;
            for _ in 0..=y {
                wait(pin(0) == 1).delay(31);
                nop().delay(8);
                shift_in(pins, 1);
                wait(pin(0) == 0);
            }
        }
    }
}

/// The 5 bytes of a reading from the two words of [`read`], or `None` when
/// the checksum (the sum of the first four bytes) is wrong. A DHT22 gives
/// humidity in tenths of a percent in bytes 0-1 and temperature in tenths
/// of a degree in bytes 2-3 (bit 15 is the sign); a DHT11 gives whole units
/// in bytes 0 and 2.
pub fn decode(words: [u32; 2]) -> Option<[u8; 5]> {
    let bits = u64::from(words[0] & 0xF_FFFF) << 20 | u64::from(words[1] & 0xF_FFFF);
    let bytes: [u8; 5] = core::array::from_fn(|i| (bits >> (32 - 8 * i)) as u8);
    let sum = bytes[..4].iter().fold(0u8, |s, &b| s.wrapping_add(b));
    (sum == bytes[4]).then_some(bytes)
}

/// Temperature of a DHT22 reading in tenths of a degree Celsius.
pub fn dht22_temperature(bytes: [u8; 5]) -> i16 {
    let raw = i16::from(bytes[2] & 0x7F) << 8 | i16::from(bytes[3]);
    if bytes[2] & 0x80 != 0 { -raw } else { raw }
}
