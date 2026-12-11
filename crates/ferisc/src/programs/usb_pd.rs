//! USB Power Delivery messages on the CC wire: 4b5b coded, then biphase
//! mark coded at 300 kbit/s. [`encode`] builds a packet's half cells for
//! `spdif::tx` (one per step: `CLKDIV` 99 at 60 MHz), `bmc::rx`
//! receives, and [`decode`] finds the packets in the bits.
//!
//! The CC wire also needs the analogue side (a 1.1 V swing and the
//! pull-up/pull-down resistors that say who is the source): a level
//! shifter and a resistor network, or a PHY's comparator in front of the
//! receiver.

use super::bmc;

/// 4b5b code of each nibble; symbols go out least significant bit first.
const SYMBOLS: [u8; 16] = [
    0x1E, 0x09, 0x14, 0x15, 0x0A, 0x0B, 0x0E, 0x0F, 0x12, 0x13, 0x16, 0x17, 0x1A, 0x1B, 0x1C, 0x1D,
];

/// K-codes.
pub const SYNC1: u8 = 0x18;
pub const SYNC2: u8 = 0x11;
pub const SYNC3: u8 = 0x06;
pub const RST1: u8 = 0x07;
pub const RST2: u8 = 0x19;
pub const EOP: u8 = 0x0D;

/// Who a packet is for: its start-of-packet ordered set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sop {
    /// The port partner.
    Sop,
    /// The cable plug at the near end.
    SopPrime,
    /// The cable plug at the far end.
    SopDoublePrime,
}

impl Sop {
    const fn ordered_set(self) -> [u8; 4] {
        match self {
            Sop::Sop => [SYNC1, SYNC1, SYNC1, SYNC2],
            Sop::SopPrime => [SYNC1, SYNC1, SYNC3, SYNC3],
            Sop::SopDoublePrime => [SYNC1, SYNC3, SYNC1, SYNC3],
        }
    }
}

/// A packet found by [`decode`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Packet {
    /// A message with a good CRC: its header and data objects.
    Message { sop: Sop, header: u16, objects: Vec<u32> },
    /// A message whose CRC or coding is wrong.
    Bad(Sop),
    /// The Hard Reset ordered set.
    HardReset,
}

/// Message types: control messages (no data objects) ...
pub const GOOD_CRC: u8 = 0x01;
pub const ACCEPT: u8 = 0x03;
pub const PS_RDY: u8 = 0x06;
pub const GET_SOURCE_CAP: u8 = 0x07;
/// ... and data messages.
pub const SOURCE_CAPABILITIES: u8 = 0x01;
pub const REQUEST: u8 = 0x02;

/// CRC-32 of USB-PD (that of Ethernet), sent least significant byte first.
pub fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |mut crc, &b| {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { crc >> 1 ^ 0xEDB8_8320 } else { crc >> 1 };
        }
        crc
    })
}

/// A message header (revision 3.0): message type, number of data objects,
/// message ID (0 to 7), and whether the sender is the source and the
/// downstream-facing port.
pub const fn header(kind: u8, objects: u8, id: u8, source: bool, dfp: bool) -> u16 {
    (objects as u16 & 7) << 12
        | (id as u16 & 7) << 9
        | (source as u16) << 8
        | 0b10 << 6
        | (dfp as u16) << 5
        | (kind as u16 & 0x1F)
}

/// The number of data objects in a header.
pub const fn object_count(header: u16) -> usize {
    (header >> 12 & 7) as usize
}

/// A fixed supply power data object: `millivolts` (multiple of 50) and
/// `milliamps` (multiple of 10) at most.
pub const fn fixed_pdo(millivolts: u32, milliamps: u32) -> u32 {
    ((millivolts / 50) & 0x3FF) << 10 | ((milliamps / 10) & 0x3FF)
}

/// A fixed supply request for power data object `position` (1 to 7),
/// operating and maximum current in mA.
pub const fn request(position: u8, operating_ma: u32, max_ma: u32) -> u32 {
    (position as u32 & 7) << 28 | ((operating_ma / 10) & 0x3FF) << 10 | ((max_ma / 10) & 0x3FF)
}

fn push_symbol(bits: &mut Vec<bool>, symbol: u8) {
    bits.extend((0..5).map(|i| symbol >> i & 1 == 1));
}

/// The bits of a packet: preamble (64 bits, 0 first), ordered set,
/// header, data objects and CRC (each byte low nibble first), EOP.
pub fn packet_bits(sop: Sop, header: u16, objects: &[u32]) -> Vec<bool> {
    let mut bits: Vec<bool> = (0..64).map(|i| i % 2 == 1).collect();
    sop.ordered_set().iter().for_each(|&k| push_symbol(&mut bits, k));
    let mut bytes = header.to_le_bytes().to_vec();
    objects.iter().for_each(|o| bytes.extend(o.to_le_bytes()));
    let crc = crc32(&bytes);
    bytes.extend(crc.to_le_bytes());
    for b in bytes {
        push_symbol(&mut bits, SYMBOLS[usize::from(b & 15)]);
        push_symbol(&mut bits, SYMBOLS[usize::from(b >> 4)]);
    }
    push_symbol(&mut bits, EOP);
    bits
}

/// The bits of a Hard Reset: preamble and RST-1 RST-1 RST-1 RST-2.
pub fn hard_reset_bits() -> Vec<bool> {
    let mut bits: Vec<bool> = (0..64).map(|i| i % 2 == 1).collect();
    [RST1, RST1, RST1, RST2].iter().for_each(|&k| push_symbol(&mut bits, k));
    bits
}

/// A packet's half cells for `spdif::tx` (see [`bmc::encode`]).
pub fn encode(sop: Sop, header: u16, objects: &[u32]) -> Vec<u32> {
    bmc::encode(&packet_bits(sop, header, objects))
}

fn symbol_at(bits: &[bool], at: usize) -> Option<u8> {
    let s = bits.get(at..at + 5)?;
    Some(s.iter().enumerate().fold(0, |v, (i, &b)| v | u8::from(b) << i))
}

/// The packets in received `bits` (from `bmc::bits`): each ordered set
/// found starts one, up to its EOP.
pub fn decode(bits: &[bool]) -> Vec<Packet> {
    let sets = [Sop::Sop, Sop::SopPrime, Sop::SopDoublePrime];
    let mut packets = Vec::new();
    let mut i = 0;
    while i + 20 <= bits.len() {
        let set: Vec<u8> = (0..4).filter_map(|k| symbol_at(bits, i + 5 * k)).collect();
        if set == [RST1, RST1, RST1, RST2] {
            packets.push(Packet::HardReset);
            i += 20;
            continue;
        }
        let Some(sop) = sets.into_iter().find(|s| s.ordered_set()[..] == set[..]) else {
            i += 1;
            continue;
        };
        i += 20;
        let mut nibbles = Vec::new();
        let mut ok = false;
        while let Some(s) = symbol_at(bits, i) {
            i += 5;
            if s == EOP {
                ok = true;
                break;
            }
            match SYMBOLS.iter().position(|&c| c == s) {
                Some(n) => nibbles.push(n as u8),
                None => break,
            }
        }
        let bytes: Vec<u8> = nibbles.chunks(2).map(|p| p[0] | p.get(1).unwrap_or(&0) << 4).collect();
        let good = ok && nibbles.len() % 2 == 0 && bytes.len() >= 6 && {
            let (data, crc) = bytes.split_at(bytes.len() - 4);
            let header = u16::from_le_bytes([data[0], data[1]]);
            crc32(data).to_le_bytes() == crc && data.len() == 2 + 4 * object_count(header)
        };
        packets.push(if good {
            let header = u16::from_le_bytes([bytes[0], bytes[1]]);
            let objects = bytes[2..bytes.len() - 4]
                .chunks(4)
                .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect();
            Packet::Message { sop, header, objects }
        } else {
            Packet::Bad(sop)
        });
    }
    packets
}
