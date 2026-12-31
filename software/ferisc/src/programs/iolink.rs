//! IO-Link (IEC 61131-9) point-to-point sensor link, M-sequences of type 0
//! (on-request data, 1 octet): UART 8E1 at COM1 4800, COM2 38,400 or COM3
//! 230,400 baud through an IO-Link PHY, `uart::tx_frame(.., 9, 1)` and
//! `uart::rx_frame(.., 9, ..)` with [`uart::with_parity`](super::uart::with_parity).
//! The master sends MC and CKT (and an octet when it writes), the device
//! answers with an octet when read, then CKS.

/// The 6-bit checksum of IO-Link: XOR of the octets (with the checksum
/// bits of the last one 0) seeded with 0x52, compressed to 6 bits.
pub fn checksum(octets: &[u8]) -> u8 {
    let x = octets.iter().fold(0x52u8, |c, &b| c ^ b);
    let bit = |n: u8| x >> n & 1;
    (bit(7) ^ bit(5) ^ bit(3) ^ bit(1)) << 5
        | (bit(6) ^ bit(4) ^ bit(2) ^ bit(0)) << 4
        | (bit(7) ^ bit(6)) << 3
        | (bit(5) ^ bit(4)) << 2
        | (bit(3) ^ bit(2)) << 1
        | (bit(1) ^ bit(0))
}

/// Communication channel of an M-sequence.
pub const PROCESS: u8 = 0;
pub const PAGE: u8 = 1;
pub const DIAGNOSIS: u8 = 2;
pub const ISDU: u8 = 3;

/// The master's message of a type-0 M-sequence: MC (read or write,
/// channel, address) and CKT, plus the octet to write.
pub fn master(read: bool, channel: u8, address: u8, write: Option<u8>) -> Vec<u8> {
    let mc = u8::from(read) << 7 | (channel & 3) << 5 | (address & 31);
    let mut m = vec![mc, 0];
    m.extend(write);
    let ckt = checksum(&m); // M-sequence type 0 in bits 7 and 6
    m[1] = ckt;
    m
}

/// The device's answer: the octet read (if any) and CKS (event flag,
/// process data valid, checksum).
pub fn device(read: Option<u8>, event: bool, pd_valid: bool) -> Vec<u8> {
    let mut m: Vec<u8> = read.into_iter().collect();
    m.push(u8::from(event) << 7 | u8::from(pd_valid) << 6);
    let cks = checksum(&m);
    *m.last_mut().unwrap() |= cks;
    m
}

/// Whether the checksum bits (5 to 0 of the last octet) of a message are
/// right.
pub fn check(message: &[u8]) -> bool {
    let Some((&last, rest)) = message.split_last() else { return false };
    let mut m = rest.to_vec();
    m.push(last & 0xC0);
    checksum(&m) == last & 0x3F
}

/// The octets of 9-bit frames (8 data bits and even parity) for
/// `uart::tx_frame`.
pub fn frames(octets: &[u8]) -> Vec<u32> {
    octets.iter().map(|&b| super::uart::with_parity(u32::from(b), 8, super::uart::Parity::Even)).collect()
}
