//! Modbus RTU: binary frames on RS-485 (8E1 by default, 8N2 without
//! parity), a slave address, a function code, data and a CRC-16, frames
//! separated by 3.5 characters of silence. [`rs485::tx`](super::rs485::tx)
//! with 9 data bits sends them with the parity bit and the driver enable,
//! [`uart::rx_frame`](super::uart::rx_frame) with 9 data bits receives
//! them; these helpers build and check the frames.

use super::uart::{self, Parity};

/// The Modbus CRC-16 (polynomial 0xA001 reflected, initial value 0xFFFF),
/// sent low byte first.
pub fn crc16(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0xFFFFu16, |mut crc, &b| {
        crc ^= u16::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { crc >> 1 ^ 0xA001 } else { crc >> 1 };
        }
        crc
    })
}

/// A frame: the bytes and their CRC.
pub fn frame(bytes: &[u8]) -> Vec<u8> {
    let crc = crc16(bytes);
    let mut f = bytes.to_vec();
    f.extend_from_slice(&crc.to_le_bytes());
    f
}

/// Read Holding Registers (function 3).
pub fn read_holding_registers(slave: u8, start: u16, count: u16) -> Vec<u8> {
    let [s0, s1] = start.to_be_bytes();
    let [c0, c1] = count.to_be_bytes();
    frame(&[slave, 0x03, s0, s1, c0, c1])
}

/// Write Single Register (function 6).
pub fn write_single_register(slave: u8, register: u16, value: u16) -> Vec<u8> {
    let [r0, r1] = register.to_be_bytes();
    let [v0, v1] = value.to_be_bytes();
    frame(&[slave, 0x06, r0, r1, v0, v1])
}

/// The bytes of a frame without its CRC, `None` if the CRC is wrong.
pub fn check(frame: &[u8]) -> Option<&[u8]> {
    let (body, crc) = frame.split_at(frame.len().checked_sub(2)?);
    (crc16(body).to_le_bytes() == crc).then_some(body)
}

/// The registers of a Read Holding Registers response (address, 3, byte
/// count, registers, CRC).
pub fn registers(response: &[u8]) -> Option<Vec<u16>> {
    let body = check(response)?;
    if body.len() < 3 || body[1] != 0x03 || usize::from(body[2]) != body.len() - 3 {
        return None;
    }
    Some(body[3..].chunks(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect())
}

/// The words of a frame for `rs485::tx(steps, 9)` in 8E1.
pub fn words(frame: &[u8]) -> Vec<u32> {
    frame.iter().map(|&b| uart::with_parity(u32::from(b), 8, Parity::Even)).collect()
}
