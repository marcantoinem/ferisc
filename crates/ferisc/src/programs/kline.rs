//! K-line diagnostics (ISO 14230 KWP2000 and ISO 9141-2 OBD-II): a
//! single wire to the car through an L9637 or similar, 10,400 baud 8N1
//! (`uart::tx`, `uart::rx` on the transceiver's RX, which echoes the
//! tester's own bytes). Fast initialisation: the line low for 25 ms then
//! high for 25 ms (the host drives it with `EXEC set pins`), then
//! StartCommunication. Messages: a format byte (0x80 plus the length, 0xC0
//! with functional addressing),
//! target, source, service bytes and a checksum (the sum modulo 256).

/// Tester address and the functional address of OBD ECUs.
pub const TESTER: u8 = 0xF1;
pub const ECU: u8 = 0x33;
/// StartCommunication request and its positive response.
pub const START_COMMUNICATION: u8 = 0x81;
pub const START_COMMUNICATION_OK: u8 = 0xC1;

/// A message from `source` to `target` with `data` (1 to 63 bytes),
/// `functional` for a functional address (all OBD ECUs).
pub fn message(functional: bool, target: u8, source: u8, data: &[u8]) -> Vec<u8> {
    assert!((1..=63).contains(&data.len()), "kline::message: 1 to 63 data bytes");
    let format = if functional { 0xC0 } else { 0x80 };
    let mut m = vec![format | data.len() as u8, target, source];
    m.extend_from_slice(data);
    let sum = m.iter().fold(0u8, |s, &b| s.wrapping_add(b));
    m.push(sum);
    m
}

/// (target, source, data) of a message whose length and checksum are
/// right.
pub fn parse(bytes: &[u8]) -> Option<(u8, u8, &[u8])> {
    let len = usize::from(*bytes.first()? & 0x3F);
    let end = 3 + len;
    if bytes.len() <= end || bytes[0] & 0x80 == 0 {
        return None;
    }
    let sum = bytes[..end].iter().fold(0u8, |s, &b| s.wrapping_add(b));
    (sum == bytes[end]).then(|| (bytes[1], bytes[2], &bytes[3..end]))
}
