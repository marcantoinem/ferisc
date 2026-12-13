//! M-Bus (EN 13757, wired meter reading): UART 8E1 at 2400 baud through an
//! M-Bus level converter (`uart::tx_frame(.., 9, 1)`,
//! `uart::rx_frame(.., 9, ..)`). Long frames: 0x68, L, L, 0x68, C, A, CI,
//! data, checksum (sum of C to the data), 0x16; short frames 0x10, C, A,
//! checksum, 0x16; the single character 0xE5 acknowledges.

/// Control fields.
pub const SND_NKE: u8 = 0x40;
pub const REQ_UD2: u8 = 0x5B;
pub const RSP_UD: u8 = 0x08;
pub const ACK: u8 = 0xE5;

/// A short frame.
pub fn short(c: u8, address: u8) -> Vec<u8> {
    vec![0x10, c, address, c.wrapping_add(address), 0x16]
}

/// A long frame.
pub fn long(c: u8, address: u8, ci: u8, data: &[u8]) -> Vec<u8> {
    let l = 3 + data.len() as u8;
    let mut f = vec![0x68, l, l, 0x68, c, address, ci];
    f.extend_from_slice(data);
    let sum = f[4..].iter().fold(0u8, |s, &b| s.wrapping_add(b));
    f.extend([sum, 0x16]);
    f
}

/// A parsed frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Frame {
    Ack,
    Short { c: u8, address: u8 },
    Long { c: u8, address: u8, ci: u8, data: Vec<u8> },
}

/// The frame at the start of `bytes`, if its form and checksum are right.
pub fn parse(bytes: &[u8]) -> Option<Frame> {
    let sum = |b: &[u8]| b.iter().fold(0u8, |s, &x| s.wrapping_add(x));
    match *bytes.first()? {
        0xE5 => Some(Frame::Ack),
        0x10 if bytes.len() >= 5 && bytes[4] == 0x16 && sum(&bytes[1..3]) == bytes[3] => Some(Frame::Short { c: bytes[1], address: bytes[2] }),
        0x68 => {
            let l = usize::from(*bytes.get(1)?);
            if bytes.len() < l + 6 || bytes[2] != bytes[1] || bytes[3] != 0x68 || l < 3 || bytes[l + 5] != 0x16 || sum(&bytes[4..4 + l]) != bytes[4 + l] {
                return None;
            }
            Some(Frame::Long { c: bytes[4], address: bytes[5], ci: bytes[6], data: bytes[7..4 + l].to_vec() })
        }
        _ => None,
    }
}
