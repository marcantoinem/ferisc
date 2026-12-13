//! FlySky i-BUS servo frames (FS-iA6B and similar receivers to flight
//! controllers): 115,200 baud 8N1 (`uart::tx` and `uart::rx`), a 32-byte
//! frame every 7 ms: 0x20, 0x40, 14 channels of 16 bits (1000 to 2000
//! us) little endian, and a checksum: 0xFFFF minus the sum of the first 30
//! bytes, little endian.

/// A frame of 14 channels.
pub fn frame(channels: &[u16; 14]) -> Vec<u8> {
    let mut f = vec![0x20, 0x40];
    for c in channels {
        f.extend(c.to_le_bytes());
    }
    let sum = f.iter().fold(0u16, |s, &b| s.wrapping_add(u16::from(b)));
    f.extend((0xFFFF - sum).to_le_bytes());
    f
}

/// The channels of a frame whose header and checksum are right.
pub fn channels(f: &[u8]) -> Option<[u16; 14]> {
    if f.len() < 32 || f[..2] != [0x20, 0x40] {
        return None;
    }
    let sum = f[..30].iter().fold(0u16, |s, &b| s.wrapping_add(u16::from(b)));
    if (0xFFFF - sum).to_le_bytes() != f[30..32] {
        return None;
    }
    Some(core::array::from_fn(|i| u16::from_le_bytes([f[2 + 2 * i], f[3 + 2 * i]])))
}
