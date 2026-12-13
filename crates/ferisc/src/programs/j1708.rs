//! SAE J1708 / J1587, the heavy-vehicle serial bus: 9600 baud 8N1 on an
//! RS-485-like pair (`uart::tx` with a transceiver, `uart::rx`). A message
//! is a MID byte, data bytes and a checksum that makes the sum of all the
//! bytes 0 modulo 256, at most 21 bytes, with an idle gap of at least 10
//! bit times (12 when arbitrating) before it.

/// A message: `mid`, `data`, checksum.
pub fn message(mid: u8, data: &[u8]) -> Vec<u8> {
    let mut m = vec![mid];
    m.extend_from_slice(data);
    let sum = m.iter().fold(0u8, |s, &b| s.wrapping_add(b));
    m.push(sum.wrapping_neg());
    m
}

/// (MID, data) of a message whose checksum is right.
pub fn parse(bytes: &[u8]) -> Option<(u8, &[u8])> {
    let sum = bytes.iter().fold(0u8, |s, &b| s.wrapping_add(b));
    (bytes.len() >= 2 && sum == 0).then(|| (bytes[0], &bytes[1..bytes.len() - 1]))
}
