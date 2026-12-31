//! SpaceWire (ECSS-E-ST-50-12C) data-strobe encoding: the bits on the D line, a
//! strobe on the S line that changes whenever D does not, so D xor S changes
//! every bit and gives the receiver the clock. The host encodes characters into
//! (D, S) samples for [`parallel::out`](super::parallel::out) with a width of
//! 2, one sample per bit (6 steps at `CLKDIV` 0 for the 10 Mbit/s of link
//! start-up); [`decode`] reads them back.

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
    for (flag, data) in chars.iter().flat_map(|&c| symbols(c)) {
        let ones = previous.iter().chain([&flag]).filter(|&&b| b).count();
        out.push(ones % 2 == 0);
        out.push(flag);
        out.extend(&data);
        previous = data;
    }
    out
}

/// The data-control flag and the data of each character that sends `c`.
fn symbols(c: Char) -> Vec<(bool, Vec<bool>)> {
    let control = |code: u8| (true, vec![code & 1 == 1, code & 2 == 2]);
    match c {
        Char::Data(b) => vec![(false, (0..8).map(|i| b >> i & 1 == 1).collect())],
        Char::Fct => vec![control(0)],
        Char::Eop => vec![control(2)],
        Char::Eep => vec![control(1)],
        Char::Null => vec![control(3), control(0)],
    }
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
        let char = match (flag, value, escape) {
            (false, v, false) => Some(Char::Data(v)),
            (true, 3, false) => None,
            (true, 0, true) => Some(Char::Null),
            (true, 0, false) => Some(Char::Fct),
            (true, 2, false) => Some(Char::Eop),
            (true, 1, false) => Some(Char::Eep),
            _ => return None,
        };
        escape = char.is_none();
        chars.extend(char);
    }
    Some(chars)
}
