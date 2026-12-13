//! SpaceWire (ECSS-E-ST-50-12C) data-strobe encoding: on the D line the
//! bits, on the S line a strobe that changes whenever D does not, so D xor
//! S changes every bit and the receiver recovers the clock from it. The
//! host encodes characters into (D, S) samples for
//! [`parallel::out`](super::parallel::out) with a width of 2, one sample per
//! bit (at the 10 Mbit/s of link start-up: 6 steps at `CLKDIV` 0);
//! [`decode`] reads them back.

/// A character on the link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Char {
    Data(u8),
    /// Flow control token.
    Fct,
    /// Normal end of packet.
    Eop,
    /// Error end of packet.
    Eep,
    /// NULL (ESC then FCT), sent when there is nothing else.
    Null,
}

/// The bits of `chars`, each with its parity bit, data-control flag and
/// data (least significant first): parity makes the bits from the previous
/// character's data to this flag odd.
pub fn bits(chars: &[Char]) -> Vec<bool> {
    let mut out = Vec::new();
    let mut previous: Vec<bool> = Vec::new();
    let mut push = |flag: bool, data: Vec<bool>, out: &mut Vec<bool>| {
        let ones = previous.iter().chain(std::iter::once(&flag)).filter(|&&b| b).count();
        out.push(ones % 2 == 0);
        out.push(flag);
        out.extend(&data);
        previous = data;
    };
    for &c in chars {
        let control = |code: u8| vec![code & 1 == 1, code & 2 == 2];
        match c {
            Char::Data(b) => push(false, (0..8).map(|i| b >> i & 1 == 1).collect(), &mut out),
            Char::Fct => push(true, control(0), &mut out),
            Char::Eop => push(true, control(2), &mut out),
            Char::Eep => push(true, control(1), &mut out),
            Char::Null => {
                push(true, control(3), &mut out);
                push(true, control(0), &mut out);
            }
        }
    }
    out
}

/// (D, S) for each bit, S starting low.
pub fn data_strobe(bits: &[bool]) -> Vec<(bool, bool)> {
    let (mut d, mut s) = (false, false);
    bits.iter()
        .map(|&b| {
            if b == d {
                s = !s;
            }
            d = b;
            (d, s)
        })
        .collect()
}

/// Words for [`parallel::out`](super::parallel::out) with a width of 2 (D
/// on the first pin, S on the second), both lines low before and after.
pub fn words(chars: &[Char]) -> Vec<u32> {
    let mut samples = vec![0u32; 2];
    samples.extend(data_strobe(&bits(chars)).into_iter().map(|(d, s)| u32::from(d) | u32::from(s) << 1));
    super::parallel::pack(2, &samples)
}

/// Characters from the bits recovered on the link (D at each change of D
/// xor S), starting at the first NULL; `None` on a parity error.
pub fn decode(bits: &[bool]) -> Option<Vec<Char>> {
    // The first NULL: parity, 1, 1, 1 (ESC), parity, 1, 0, 0 (FCT).
    let start = (0..bits.len().saturating_sub(8)).find(|&i| bits[i + 1..i + 4] == [true, true, true] && bits[i + 5..i + 8] == [true, false, false])?;
    let mut chars = Vec::new();
    let mut i = start;
    let mut previous: Vec<bool> = Vec::new();
    let mut escape = false;
    while i + 4 <= bits.len() {
        let flag = bits[i + 1];
        let len = if flag { 2 } else { 8 };
        if i + 2 + len > bits.len() {
            break;
        }
        let data = bits[i + 2..i + 2 + len].to_vec();
        let ones = previous.iter().chain([&bits[i], &flag]).filter(|&&b| b).count();
        if !previous.is_empty() && ones % 2 == 0 {
            return None;
        }
        previous = data.clone();
        i += 2 + len;
        let value = data.iter().rev().fold(0u8, |v, &b| v << 1 | u8::from(b));
        match (flag, value, escape) {
            (false, v, false) => chars.push(Char::Data(v)),
            (true, 3, false) => escape = true,
            (true, 0, true) => {
                chars.push(Char::Null);
                escape = false;
            }
            (true, 0, false) => chars.push(Char::Fct),
            (true, 2, false) => chars.push(Char::Eop),
            (true, 1, false) => chars.push(Char::Eep),
            _ => return None,
        }
    }
    Some(chars)
}
