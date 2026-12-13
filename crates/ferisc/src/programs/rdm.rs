//! RDM (ANSI E1.20), the configuration protocol that shares the DMX512
//! line: packets after a break like DMX frames ([`dmx512::tx`](super::dmx512::tx)
//! and [`dmx512::rx`](super::dmx512::rx), 250 kbit/s), start code 0xCC, with
//! UIDs, a command class, a parameter ID and a 16-bit additive checksum.

/// RDM start code and sub-start code.
pub const START_CODE: u8 = 0xCC;
pub const SUB_START_CODE: u8 = 0x01;
/// Command classes.
pub const GET_COMMAND: u8 = 0x20;
pub const GET_COMMAND_RESPONSE: u8 = 0x21;
pub const SET_COMMAND: u8 = 0x30;
/// Parameter IDs.
pub const DEVICE_INFO: u16 = 0x0060;
pub const IDENTIFY_DEVICE: u16 = 0x1000;

/// A request or response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packet {
    pub destination: [u8; 6],
    pub source: [u8; 6],
    pub transaction: u8,
    /// Port ID in a request, response type in a response.
    pub port: u8,
    pub message_count: u8,
    pub sub_device: u16,
    pub command_class: u8,
    pub pid: u16,
    pub data: Vec<u8>,
}

/// The bytes of a packet, from the start code to the checksum.
pub fn encode(p: &Packet) -> Vec<u8> {
    let mut b = vec![START_CODE, SUB_START_CODE, 24 + p.data.len() as u8];
    b.extend(p.destination);
    b.extend(p.source);
    b.extend([p.transaction, p.port, p.message_count]);
    b.extend(p.sub_device.to_be_bytes());
    b.push(p.command_class);
    b.extend(p.pid.to_be_bytes());
    b.push(p.data.len() as u8);
    b.extend(&p.data);
    let sum = b.iter().fold(0u16, |s, &x| s.wrapping_add(u16::from(x)));
    b.extend(sum.to_be_bytes());
    b
}

/// The packet in `bytes` (from the start code), if its length and checksum
/// are right.
pub fn decode(bytes: &[u8]) -> Option<Packet> {
    let len = usize::from(*bytes.get(2)?);
    if bytes.len() < len + 2 || bytes[0] != START_CODE || bytes[1] != SUB_START_CODE || len < 24 {
        return None;
    }
    let sum = bytes[..len].iter().fold(0u16, |s, &x| s.wrapping_add(u16::from(x)));
    if sum.to_be_bytes() != bytes[len..len + 2] {
        return None;
    }
    let six = |at: usize| -> [u8; 6] { bytes[at..at + 6].try_into().unwrap() };
    Some(Packet {
        destination: six(3),
        source: six(9),
        transaction: bytes[15],
        port: bytes[16],
        message_count: bytes[17],
        sub_device: u16::from_be_bytes([bytes[18], bytes[19]]),
        command_class: bytes[20],
        pid: u16::from_be_bytes([bytes[21], bytes[22]]),
        data: bytes[24..24 + usize::from(bytes[23])].to_vec(),
    })
}
