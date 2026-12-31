//! EM4100 (EM4102) read-only 125 kHz RFID tags: a tag sends its 64-bit
//! frame over and over in Manchester code at 1/64 of the carrier (2 kbit/s),
//! which [`manchester::rx`](super::manchester::rx) reads from the
//! demodulated envelope of a reader front end; [`decode`] finds the frames.
//! [`frame`] builds one, to emulate a tag with
//! [`manchester::tx`](super::manchester::tx).

/// The 64 bits of a tag's frame: 9 ones (header), then the 40 bits of the
/// version (or customer) byte and the 32-bit serial number, most
/// significant first, in 10 rows of 4 bits each followed by its even
/// parity, then 4 even column parity bits and a stop bit 0.
pub fn frame(version: u8, serial: u32) -> [bool; 64] {
    let data = u64::from(version) << 32 | u64::from(serial);
    let mut bits = [false; 64];
    bits[..9].fill(true);
    let mut columns = [false; 4];
    for row in 0..10 {
        let nibble = (data >> (36 - 4 * row)) & 15;
        let mut parity = false;
        for c in 0..4 {
            let b = nibble >> (3 - c) & 1 == 1;
            bits[9 + 5 * row + c] = b;
            parity ^= b;
            columns[c] ^= b;
        }
        bits[9 + 5 * row + 4] = parity;
    }
    bits[59..63].copy_from_slice(&columns);
    bits
}

/// Words for [`manchester::tx`](super::manchester::tx): the frame
/// `repeats` times, 2 words each.
pub fn words(version: u8, serial: u32, repeats: usize) -> Vec<u32> {
    let f = frame(version, serial);
    let pack = |bits: &[bool]| bits.iter().fold(0u32, |w, &b| w << 1 | u32::from(b));
    (0..repeats).flat_map(|_| [pack(&f[..32]), pack(&f[32..])]).collect()
}

/// The tags found in a received bit stream (words of
/// [`manchester::rx`](super::manchester::rx), first bit at the top), as
/// (version, serial): every frame whose parities check, in either Manchester
/// polarity.
pub fn decode(words: &[u32]) -> Vec<(u8, u32)> {
    let bits: Vec<bool> = words.iter().flat_map(|&w| (0..32).rev().map(move |i| w >> i & 1 == 1)).collect();
    for invert in [false, true] {
        let bits: Vec<bool> = bits.iter().map(|&b| b ^ invert).collect();
        let found = tags(&bits);
        if !found.is_empty() {
            return found;
        }
    }
    Vec::new()
}

fn tags(bits: &[bool]) -> Vec<(u8, u32)> {
    let mut found = Vec::new();
    let mut i = 0;
    while let Some(frame) = bits.get(i..i + 64) {
        let tag = check(frame);
        i += if tag.is_some() { 64 } else { 1 };
        found.extend(tag);
    }
    found
}

fn check(f: &[bool]) -> Option<(u8, u32)> {
    if !f[..9].iter().all(|&b| b) || f[63] {
        return None;
    }
    let mut data = 0u64;
    let mut columns = [false; 4];
    for row in 0..10 {
        let r = &f[9 + 5 * row..14 + 5 * row];
        if r.iter().filter(|&&b| b).count() % 2 == 1 {
            return None;
        }
        for c in 0..4 {
            data = data << 1 | u64::from(r[c]);
            columns[c] ^= r[c];
        }
    }
    (0..4).all(|c| columns[c] == f[59 + c]).then_some(((data >> 32) as u8, data as u32))
}
