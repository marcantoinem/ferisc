//! Infrared remote controls, sent through an IR LED: bursts of a carrier
//! (36 to 40 kHz) and spaces. [`tx`] plays any sequence of bursts and
//! spaces; [`nec`], [`rc5`] and [`sirc`] build the sequences of three
//! common protocols. To receive, a demodulating receiver (TSOP38238 and the
//! like) gives the envelope: [`nec::rx`](super::nec::rx) decodes NEC, and
//! [`pulse::levels`](super::pulse::levels) times every level for any other
//! protocol.

use crate::prelude::*;

/// Carrier transmitter: the OUT pin drives the LED. A carrier period is
/// `high_steps` steps high (1 to 32) then `low_steps` low (2 to 33); a duty
/// cycle of 1/3 to 1/4 is usual. 38 kHz with 1 + 2 steps is a step rate of
/// 114 kHz, `CLKDIV` 0x0051020D at 60 MHz (526.3 clocks, exact on average
/// with the fractional divider).
///
/// Each word the host queues is a burst or a space of a number of carrier
/// periods ([`segment`]). Every segment starts with 2 more steps low, which
/// lengthens the spaces by less than a carrier period. When the FIFO runs
/// dry the LED stays off.
#[program(out_count = 1, shift(autopull, pull_threshold = 32))]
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

/// An RC5 frame at 36 kHz: 14 bi-phase bits of 1.778 ms (a 1 is a space
/// then a burst, a 0 the opposite): two start bits (the second is the
/// inverse of command bit 6, RC5X), the toggle bit, 5 address bits and 6
/// command bits, most significant first. The leading space of the first
/// start bit is the idle line, so the sequence starts with a burst.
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
