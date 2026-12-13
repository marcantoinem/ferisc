//! DCF77, the German long-wave time signal (77.5 kHz, Mainflingen): every
//! second but the last of a minute the carrier drops for 100 ms (a 0) or
//! 200 ms (a 1), and the 59 bits of a minute give the time of the next
//! minute in BCD. A receiver module's output, timed by
//! [`pulse::levels`](super::pulse::levels), is decoded by [`decode`];
//! [`levels`] builds the signal for a test bench or a clock driver through
//! [`parallel::out`](super::parallel::out) (one sample per 100 ms).

/// Local time of a minute, as DCF77 sends it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    pub minute: u8,
    pub hour: u8,
    pub day: u8,
    /// 1 (Monday) to 7.
    pub weekday: u8,
    pub month: u8,
    /// 0 to 99.
    pub year: u8,
    /// Summer time (CEST) rather than CET.
    pub summer: bool,
}

fn bcd(value: u8, bits: usize) -> Vec<bool> {
    let b = value / 10 << 4 | value % 10;
    (0..bits).map(|i| b >> i & 1 == 1).collect()
}

fn with_parity(mut bits: Vec<bool>) -> Vec<bool> {
    let parity = bits.iter().filter(|&&b| b).count() % 2 == 1;
    bits.push(parity);
    bits
}

/// The 59 bits of a minute (seconds 0 to 58), least significant BCD digit
/// bits first as on air: bit 0 is 0, 1 to 14 the (unused) weather bits,
/// 17 and 18 CEST and CET, 20 the start of time 1, then minute, hour and
/// date with even parity bits.
pub fn bits(t: Time) -> Vec<bool> {
    let mut bits = vec![false; 17];
    bits.extend([t.summer, !t.summer, false, true]);
    bits.extend(with_parity(bcd(t.minute, 7)));
    bits.extend(with_parity(bcd(t.hour, 6)));
    let date: Vec<bool> = [bcd(t.day, 6), bcd(t.weekday, 3), bcd(t.month, 5), bcd(t.year, 8)].concat();
    bits.extend(with_parity(date));
    assert_eq!(bits.len(), 59);
    bits
}

/// Carrier levels (true: full carrier), one per 100 ms, of a minute: 10
/// per second, the first one or two low, and second 59 all high (the
/// minute mark).
pub fn levels(t: Time) -> Vec<bool> {
    let mut levels = Vec::with_capacity(600);
    for bit in bits(t) {
        levels.extend((0..10).map(|k| k >= 1 + usize::from(bit)));
    }
    levels.extend([true; 10]);
    levels
}

/// Why a minute was not decoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No minute mark, or not 59 pulses after it.
    Frame,
    /// A parity bit, the start-of-time bit or a BCD digit is wrong.
    Check,
}

/// Decodes the minutes in a receiver's runs, as (carrier full, ms): each
/// one that follows a minute mark (a full-carrier run of more than 1.5 s)
/// and has 59 pulses.
pub fn decode(runs: &[(bool, u32)]) -> Vec<Result<Time, Error>> {
    let mut minutes = Vec::new();
    let mut i = 0;
    while i < runs.len() {
        if runs[i].0 && runs[i].1 > 1500 {
            let pulses: Vec<u32> = runs[i + 1..].iter().filter(|r| !r.0).take(59).map(|r| r.1).collect();
            if pulses.len() < 59 {
                break;
            }
            let ends_well = runs[i + 1..].iter().take(117).skip(1).step_by(2).all(|r| r.0 && r.1 < 1000);
            minutes.push(if ends_well && pulses.iter().all(|&ms| (60..260).contains(&ms)) {
                parse(&pulses.iter().map(|&ms| ms > 150).collect::<Vec<_>>())
            } else {
                Err(Error::Frame)
            });
            i += 118;
            continue;
        }
        i += 1;
    }
    minutes
}

fn parse(bits: &[bool]) -> Result<Time, Error> {
    let field = |from: usize, len: usize| -> Option<u8> {
        let v = (0..len).fold(0u8, |v, i| v | u8::from(bits[from + i]) << i);
        let (tens, units) = (v >> 4, v & 15);
        (units < 10).then_some(tens * 10 + units)
    };
    let even = |from: usize, to: usize| bits[from..=to].iter().filter(|&&b| b).count() % 2 == 0;
    if bits[0] || !bits[20] || bits[17] == bits[18] || !even(21, 28) || !even(29, 35) || !even(36, 58) {
        return Err(Error::Check);
    }
    let get = |from, len| field(from, len).ok_or(Error::Check);
    Ok(Time {
        minute: get(21, 7)?,
        hour: get(29, 6)?,
        day: get(36, 6)?,
        weekday: get(42, 3)?,
        month: get(45, 5)?,
        year: get(50, 8)?,
        summer: bits[17],
    })
}
