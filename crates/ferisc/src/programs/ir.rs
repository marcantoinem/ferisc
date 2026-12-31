//! Infrared remote controls, sent through an IR LED as bursts of a carrier (36
//! to 40 kHz) and spaces. [`tx`] plays any sequence; the other functions build
//! and decode those of common protocols. To receive, a demodulating receiver
//! (TSOP38238 and the like) gives the envelope: [`nec::rx`](super::nec::rx)
//! decodes NEC, and [`pulse::levels`](super::pulse::levels) times every level
//! for any other protocol.

use crate::prelude::*;

/// Carrier transmitter: the OUT pin drives the LED. A carrier period is
/// `high_steps` steps high (1 to 32) then `low_steps` low (2 to 33), usually a
/// duty cycle of 1/3 to 1/4. 38 kHz with 1 + 2 steps is `CLKDIV` 0x0051020D at
/// 60 MHz (exact on average).
///
/// Each word the host queues is a burst or a space of a number of carrier
/// periods ([`segment`]). Every segment starts with 2 more steps low, which
/// lengthens the spaces by less than a carrier period. When the FIFO runs dry
/// the LED stays off.
#[program(out_count = 1, shift(autopull, pull_threshold = 32), timing(steps = [high_steps, low_steps, low_steps + 2]))]
pub fn tx(high_steps: u8, low_steps: u8) {
    assert!(
        (1..=32).contains(&high_steps) && (2..=33).contains(&low_steps),
        "ir::tx: 1 to 32 steps high, 2 to 33 low"
    );
    loop {
        shift_out(y, 1);
        shift_out(x, 31);
        for _ in 0..=x {
            #[delay(high_steps - 1)]
            pins = y;
            #[delay(low_steps - 2)]
            pins = null;
        }
    }
}

/// A word for [`tx`]: `periods` carrier periods (1 to 2^31) of a burst
/// (`burst` true) or of a space.
pub const fn segment(burst: bool, periods: u32) -> u32 {
    assert!(periods >= 1, "ir::segment: at least one period");
    (periods - 1) << 1 | burst as u32
}

/// The number of carrier periods of `carrier_hz` closest to `us`
/// microseconds.
pub const fn periods(us: u32, carrier_hz: u32) -> u32 {
    ((us as u64 * carrier_hz as u64 + 500_000) / 1_000_000) as u32
}

/// Bursts and spaces, as (burst, microseconds), into words for [`tx`];
/// adjacent pieces of the same kind are merged.
pub fn segments(pieces: &[(bool, u32)], carrier_hz: u32) -> Vec<u32> {
    let mut merged: Vec<(bool, u32)> = Vec::new();
    for &(burst, us) in pieces {
        match merged.last_mut() {
            Some((b, total)) if *b == burst => *total += us,
            _ => merged.push((burst, us)),
        }
    }
    merged.iter().map(|&(burst, us)| segment(burst, periods(us, carrier_hz).max(1))).collect()
}

/// An NEC frame at 38 kHz: 9 ms burst, 4.5 ms space, the address, its
/// inverse, the command and its inverse, least significant bit first (a
/// 562.5 us burst then a 562.5 us space for a 0, 1687.5 us for a 1), and a
/// final burst. [`nec::rx`](super::nec::rx) returns the 32 bits as one word.
pub fn nec(address: u8, command: u8) -> Vec<u32> {
    let bits = u32::from(address)
        | u32::from(!address) << 8
        | u32::from(command) << 16
        | u32::from(!command) << 24;
    nec_raw(bits)
}

/// An NEC frame of any 32 bits (extended 16-bit addresses), bit 0 first.
pub fn nec_raw(bits: u32) -> Vec<u32> {
    let mut pieces = vec![(true, 9000), (false, 4500)];
    for i in 0..32 {
        pieces.push((true, 562));
        pieces.push((false, if bits >> i & 1 == 1 { 1687 } else { 562 }));
    }
    pieces.push((true, 562));
    segments(&pieces, 38_000)
}

/// The NEC repeat code: 9 ms burst, 2.25 ms space, final burst.
pub fn nec_repeat() -> Vec<u32> {
    segments(&[(true, 9000), (false, 2250), (true, 562)], 38_000)
}

/// An RC5 frame at 36 kHz: 14 bi-phase bits of 1.778 ms (a 1 is a space then a
/// burst, a 0 the opposite): two start bits (the second is the inverse of
/// command bit 6, RC5X), the toggle bit, 5 address bits and 6 command bits,
/// most significant first. The first space is the idle line, so the sequence
/// starts with a burst.
pub fn rc5(toggle: bool, address: u8, command: u8) -> Vec<u32> {
    let mut bits = vec![true, command & 0x40 == 0, toggle];
    bits.extend((0..5).rev().map(|i| address >> i & 1 == 1));
    bits.extend((0..6).rev().map(|i| command >> i & 1 == 1));
    let pieces: Vec<(bool, u32)> = bits.iter().flat_map(|&b| [(!b, 889), (b, 889)]).skip(1).collect();
    segments(&pieces, 36_000)
}

/// A Sony SIRC frame at 40 kHz: 2.4 ms start burst, then the 7 command
/// bits and the address bits (`address_bits` 5, 8 or 13), least
/// significant first, each a 0.6 ms space then a burst of 1.2 ms (1) or
/// 0.6 ms (0).
pub fn sirc(command: u8, address: u16, address_bits: u8) -> Vec<u32> {
    let bits = u32::from(command & 0x7F) | u32::from(address) << 7;
    let mut pieces = vec![(true, 2400)];
    for i in 0..7 + u32::from(address_bits) {
        pieces.push((false, 600));
        pieces.push((true, if bits >> i & 1 == 1 { 1200 } else { 600 }));
    }
    segments(&pieces, 40_000)
}

/// A JVC frame at 38 kHz: 8.4 ms burst, 4.2 ms space, the address and the
/// command, least significant bit first (526 us burst then 526 us space
/// for a 0, 1574 us for a 1), and a final burst. `repeat` leaves out the
/// leader, as JVC remotes do while a key is held.
pub fn jvc(address: u8, command: u8, repeat: bool) -> Vec<u32> {
    let bits = u64::from(address) | u64::from(command) << 8;
    let leader = if repeat { None } else { Some((8400, 4200)) };
    segments(&pulse_distance(leader, 526, 526, 1574, bits, 16), 38_000)
}

/// A Samsung frame at 38 kHz: 4.5 ms burst, 4.5 ms space, the address
/// twice, the command and its inverse, least significant bit first (560 us
/// burst then 560 us space for a 0, 1690 us for a 1), and a final burst.
pub fn samsung(address: u8, command: u8) -> Vec<u32> {
    let bits = u64::from(u32::from_le_bytes([address, address, command, !command]));
    segments(&pulse_distance(Some((4500, 4500)), 560, 560, 1690, bits, 32), 38_000)
}

/// Bursts and spaces of a pulse-distance code: an optional leader (burst,
/// space in us), then `count` bits of `bits`, least significant first,
/// each a burst of `burst` us and a space of `zero` or `one` us, and a
/// final burst.
pub fn pulse_distance(leader: Option<(u32, u32)>, burst: u32, zero: u32, one: u32, bits: u64, count: u32) -> Vec<(bool, u32)> {
    let mut pieces: Vec<_> = leader.into_iter().flat_map(|(b, s)| [(true, b), (false, s)]).collect();
    for i in 0..count {
        pieces.extend([(true, burst), (false, if bits >> i & 1 == 1 { one } else { zero })]);
    }
    pieces.push((true, burst));
    pieces
}

/// Whether `us` is within 25 % of `nominal`.
fn near(us: u32, nominal: u32) -> bool {
    us * 4 >= nominal * 3 && us * 4 <= nominal * 5
}

/// Decodes a pulse-distance code (as built by [`pulse_distance`]) from the
/// receiver's envelope, as (burst, us) pieces with idle spaces at either end
/// allowed. `None` when a timing is off by more than 25 %.
pub fn decode_pulse_distance(pieces: &[(bool, u32)], leader: Option<(u32, u32)>, burst: u32, zero: u32, one: u32, count: u32) -> Option<u64> {
    let start = pieces.iter().position(|p| p.0)?;
    let p = after_leader(&pieces[start..], leader)?;
    let mut bits = 0u64;
    for i in 0..count as usize {
        let (b, s) = (*p.get(2 * i)?, *p.get(2 * i + 1)?);
        if !b.0 || b.1 == 0 || !near(b.1, burst) {
            return None;
        }
        let is_one = near(s.1, one);
        if !is_one && !near(s.1, zero) {
            return None;
        }
        bits |= u64::from(is_one) << i;
    }
    let last = p.get(2 * count as usize)?;
    (last.0 && near(last.1, burst)).then_some(bits)
}

/// The pieces after the leader, if they start with it.
fn after_leader(pieces: &[(bool, u32)], leader: Option<(u32, u32)>) -> Option<&[(bool, u32)]> {
    let Some((burst, space)) = leader else {
        return Some(pieces);
    };
    let [first, second, rest @ ..] = pieces else {
        return None;
    };
    (near(first.1, burst) && near(second.1, space)).then_some(rest)
}

/// Half-bit unit of RC6, in us.
pub const RC6_T: u32 = 444;

/// An RC6 mode 0 frame at 36 kHz, in units of `T` = 444 us: a 6T burst
/// and a 2T space (leader), the start bit 1, the mode bits 000, the
/// trailer bit (the toggle bit, 2T a half), then the 8 address and 8
/// command bits, most significant first. A bit is a burst then a space for
/// a 1, the opposite for a 0.
pub fn rc6(toggle: bool, address: u8, command: u8) -> Vec<u32> {
    let halves = rc6_halves(toggle, address, command);
    let pieces: Vec<(bool, u32)> = halves.iter().map(|&b| (b, RC6_T)).collect();
    segments(&pieces, 36_000)
}

/// The half-bit levels of an RC6 mode 0 frame (true: burst), `T` each.
fn rc6_halves(toggle: bool, address: u8, command: u8) -> Vec<bool> {
    let mut halves = vec![true; 6];
    halves.extend([false; 2]);
    let bit = |halves: &mut Vec<bool>, b: bool, width: usize| {
        halves.extend(std::iter::repeat_n(b, width));
        halves.extend(std::iter::repeat_n(!b, width));
    };
    bit(&mut halves, true, 1);
    for _ in 0..3 {
        bit(&mut halves, false, 1);
    }
    bit(&mut halves, toggle, 2);
    for b in (0..8).rev().map(|i| address >> i & 1 == 1).chain((0..8).rev().map(|i| command >> i & 1 == 1)) {
        bit(&mut halves, b, 1);
    }
    halves
}

/// Decodes an RC6 mode 0 frame from the receiver's envelope, as (burst,
/// us) pieces: (toggle, address, command), or `None` when the pieces do
/// not make a frame (each is rounded to a number of `T`).
pub fn decode_rc6(pieces: &[(bool, u32)]) -> Option<(bool, u8, u8)> {
    let start = pieces.iter().position(|p| p.0)?;
    let mut halves = Vec::new();
    for &(burst, us) in &pieces[start..] {
        let n = ((us + RC6_T / 2) / RC6_T) as usize;
        if !burst && n > 6 && halves.len() > 8 {
            break; // the idle line after the frame
        }
        halves.extend(std::iter::repeat_n(burst, n));
    }
    // The last half of the last bit may be the idle line.
    halves.resize(halves.len().max(6 + 2 + 2 * 4 + 4 + 32), false);
    if halves[..8] != [true, true, true, true, true, true, false, false] {
        return None;
    }
    let mut i = 8;
    let mut read = |width: usize| -> Option<bool> {
        let (a, b) = (halves[i], halves[i + width]);
        let ok = halves[i..i + width].iter().all(|&h| h == a) && halves[i + width..i + 2 * width].iter().all(|&h| h == b);
        i += 2 * width;
        (ok && a != b).then_some(a)
    };
    if !read(1)? {
        return None;
    }
    for _ in 0..3 {
        if read(1)? {
            return None;
        }
    }
    let toggle = read(2)?;
    let mut value = 0u16;
    for _ in 0..16 {
        value = value << 1 | u16::from(read(1)?);
    }
    Some((toggle, (value >> 8) as u8, value as u8))
}
