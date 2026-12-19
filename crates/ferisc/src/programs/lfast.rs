//! NXP LFAST frames (the physical layer of Zipwire / SIPI between
//! microcontrollers), sent by [`parallel::out`](super::parallel::out) one
//! bit a sample: the host builds the bit stream here. A frame is the sync
//! pattern 0xA84B, a header byte (payload size, logical channel, clear to
//! send), the payload, most significant bit first, and a sleep bit; the
//! line rests low between frames. SIPI transactions (header, address,
//! data, CRC-16) travel in the payload of data channel frames.

/// Payload sizes LFAST can carry, in bytes, by their size code.
const SIZES: [usize; 8] = [1, 4, 8, 12, 16, 32, 64, 36];

/// The bits of one LFAST frame: `channel` (0 to 15; 4 to 11 are the data
/// channels A to H), `payload` of 1, 4, 8, 12, 16, 32, 64 or 36 bytes,
/// then a sleep bit of 0.
pub fn frame(channel: u8, payload: &[u8]) -> Vec<bool> {
    let size = SIZES.iter().position(|&s| s == payload.len()).expect("lfast::frame: payload of 1, 4, 8, 12, 16, 32, 64 or 36 bytes");
    assert!(channel < 16, "lfast::frame: channel 0 to 15");
    let header = (size as u8) << 5 | channel << 1;
    let mut bits: Vec<bool> = (0..16).rev().map(|i| 0xA84Bu16 >> i & 1 == 1).collect();
    for byte in std::iter::once(header).chain(payload.iter().copied()) {
        bits.extend((0..8).rev().map(|i| byte >> i & 1 == 1));
    }
    bits.push(false);
    bits
}

/// CRC-16 of SIPI: CCITT polynomial 0x1021, initial value 0xFFFF, most
/// significant bit first, over the header and the payload.
pub fn sipi_crc(bytes: &[u8]) -> u16 {
    let mut crc = 0xFFFFu16;
    for &b in bytes {
        crc ^= u16::from(b) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { crc << 1 ^ 0x1021 } else { crc << 1 };
        }
    }
    crc
}

/// A SIPI transaction for an LFAST payload: header (transaction `tag` 0
/// to 7, `command` code 0 to 31, `channel` 0 to 7), the address and data
/// bytes the command carries, then the CRC.
pub fn sipi(tag: u8, command: u8, channel: u8, address: Option<u32>, data: Option<u32>) -> Vec<u8> {
    assert!(tag < 8 && command < 32 && channel < 8, "lfast::sipi: tag 0 to 7, command 0 to 31, channel 0 to 7");
    let header = u16::from(tag) << 13 | u16::from(command) << 8 | u16::from(channel) << 1;
    let mut bytes = header.to_be_bytes().to_vec();
    bytes.extend(address.iter().flat_map(|a| a.to_be_bytes()));
    bytes.extend(data.iter().flat_map(|d| d.to_be_bytes()));
    let crc = sipi_crc(&bytes);
    bytes.extend(crc.to_be_bytes());
    bytes
}

/// SIPI command codes.
pub mod command {
    pub const READ_4: u8 = 0b00010;
    pub const WRITE_4: u8 = 0b00110;
    pub const ACK: u8 = 0b01000;
    pub const READ_ANSWER: u8 = 0b01010;
    pub const TRIGGER: u8 = 0b01100;
    pub const READ_ID: u8 = 0b10010;
}
