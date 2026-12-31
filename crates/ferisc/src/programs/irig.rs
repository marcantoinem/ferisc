//! IRIG-B time code (IRIG 200, DC level shift, B00x): 100 pulses a second, each
//! 10 ms bit a high pulse of 2 ms (0), 5 ms (1) or 8 ms (position identifier).
//! A frame per second starts with two position identifiers, then seconds,
//! minutes, hours and day of year in BCD, control and straight binary seconds.
//! The host codes the frame ([`encode`]) and [`spdif::tx`](super::spdif::tx)
//! puts it out at one cell per millisecond (`CLKDIV` 59999 at 60 MHz).

/// A time of year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Time {
    pub day: u16,
    pub hours: u8,
    pub minutes: u8,
    pub seconds: u8,
}

/// What a 10 ms bit carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Symbol {
    Zero,
    One,
    Position,
}

/// The 100 symbols of a frame (no control bits).
pub fn symbols(t: Time) -> [Symbol; 100] {
    let mut s = [Symbol::Zero; 100];
    for p in [0, 9, 19, 29, 39, 49, 59, 69, 79, 89, 99] {
        s[p] = Symbol::Position;
    }
    // Binary coded decimal, least significant bit first, at these indexes.
    let mut bcd = |value: u32, slots: &[usize]| {
        let digits = (value % 10) | (value / 10 % 10) << 4 | (value / 100) << 8;
        mark_ones(&mut s, digits, slots.iter().copied());
    };
    bcd(t.seconds.into(), &[1, 2, 3, 4, 6, 7, 8]);
    bcd(t.minutes.into(), &[10, 11, 12, 13, 15, 16, 17]);
    bcd(t.hours.into(), &[20, 21, 22, 23, 25, 26]);
    bcd(t.day.into(), &[30, 31, 32, 33, 35, 36, 37, 38, 40, 41]);
    // Straight binary seconds of the day, bits 80 to 88 and 90 to 97.
    let sbs = u32::from(t.hours) * 3600 + u32::from(t.minutes) * 60 + u32::from(t.seconds);
    mark_ones(&mut s, sbs, (80..89).chain(90..98));
    s
}

/// Puts the bits of `value` at `slots`, least significant first.
fn mark_ones(symbols: &mut [Symbol; 100], value: u32, slots: impl Iterator<Item = usize>) {
    for (i, at) in slots.enumerate() {
        if value >> i & 1 == 1 {
            symbols[at] = Symbol::One;
        }
    }
}

/// The cells of consecutive frames (1 ms each, high then low), as words
/// for `spdif::tx`, first at the top.
pub fn encode(times: &[Time]) -> Vec<u32> {
    let cells: Vec<bool> = times
        .iter()
        .flat_map(|&t| symbols(t))
        .flat_map(|s| {
            let high = match s {
                Symbol::Zero => 2,
                Symbol::One => 5,
                Symbol::Position => 8,
            };
            (0..10).map(move |i| i < high)
        })
        .collect();
    cells.chunks(32).map(|c| (0..32).fold(0u32, |w, i| w << 1 | u32::from(c.get(i).copied().unwrap_or(false)))).collect()
}

/// The time in a frame's symbols.
pub fn decode(s: &[Symbol; 100]) -> Option<Time> {
    if s[0] != Symbol::Position || s[99] != Symbol::Position {
        return None;
    }
    let bcd = |slots: &[usize]| {
        let d = slots.iter().enumerate().fold(0u32, |v, (i, &at)| v | u32::from(s[at] == Symbol::One) << i);
        (d & 15) + 10 * (d >> 4 & 15) + 100 * (d >> 8)
    };
    Some(Time {
        seconds: bcd(&[1, 2, 3, 4, 6, 7, 8]) as u8,
        minutes: bcd(&[10, 11, 12, 13, 15, 16, 17]) as u8,
        hours: bcd(&[20, 21, 22, 23, 25, 26]) as u8,
        day: bcd(&[30, 31, 32, 33, 35, 36, 37, 38, 40, 41]) as u16,
    })
}
