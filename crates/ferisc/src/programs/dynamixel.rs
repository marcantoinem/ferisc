//! Dynamixel Protocol 2.0 (ROBOTIS smart servos): half-duplex UART, 8N1 at
//! 57,600 baud to 4.5 Mbaud on one data line (`uart::tx` through a
//! tri-state buffer or `rs485::tx` for RS-485 models, `uart::rx`).
//! Packets: FF FF FD 00, ID, length, instruction, parameters with byte
//! stuffing (FF FF FD becomes FF FF FD FD), CRC-16 (polynomial 0x8005).

/// Instructions.
pub const PING: u8 = 0x01;
pub const READ: u8 = 0x02;
pub const WRITE: u8 = 0x03;
/// Instruction byte of a status packet.
pub const STATUS: u8 = 0x55;

/// CRC-16/BUYPASS (polynomial 0x8005, not reflected, initial value 0).
pub fn crc16(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0u16, |mut crc, &b| {
        crc ^= u16::from(b) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { crc << 1 ^ 0x8005 } else { crc << 1 };
        }
        crc
    })
}

/// A packet to or from servo `id`.
pub fn packet(id: u8, instruction: u8, params: &[u8]) -> Vec<u8> {
    let mut stuffed = Vec::new();
    for &b in params {
        stuffed.push(b);
        if stuffed.ends_with(&[0xFF, 0xFF, 0xFD]) {
            stuffed.push(0xFD);
        }
    }
    let len = (stuffed.len() + 3) as u16;
    let mut p = vec![0xFF, 0xFF, 0xFD, 0x00, id];
    p.extend(len.to_le_bytes());
    p.push(instruction);
    p.extend(stuffed);
    let crc = crc16(&p);
    p.extend(crc.to_le_bytes());
    p
}

/// (ID, instruction, parameters unstuffed) of the packet at the start of
/// `bytes`, if its length and CRC are right.
pub fn parse(bytes: &[u8]) -> Option<(u8, u8, Vec<u8>)> {
    if bytes.len() < 10 || bytes[..4] != [0xFF, 0xFF, 0xFD, 0x00] {
        return None;
    }
    let len = usize::from(u16::from_le_bytes([bytes[5], bytes[6]]));
    let end = 7 + len;
    if bytes.len() < end || len < 3 {
        return None;
    }
    if crc16(&bytes[..end - 2]).to_le_bytes() != bytes[end - 2..end] {
        return None;
    }
    let mut params: Vec<u8> = Vec::new();
    let mut stuffing_dropped = false;
    for &b in &bytes[8..end - 2] {
        // The FD added after FF FF FD is dropped, once.
        if !stuffing_dropped && b == 0xFD && params.ends_with(&[0xFF, 0xFF, 0xFD]) {
            stuffing_dropped = true;
            continue;
        }
        stuffing_dropped = false;
        params.push(b);
    }
    Some((bytes[4], bytes[7], params))
}
