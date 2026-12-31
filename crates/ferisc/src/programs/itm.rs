//! ARM CoreSight ITM trace over SWO in UART (NRZ) mode: a Cortex-M's
//! `printf` and event channels on one pin, read with `uart::rx` at the
//! SWO baud rate (`TPIU_ACPR`). Packets: synchronisation (five 0x00 then
//! 0x80), and software source (stimulus port) packets, a header (port in
//! bits 7 to 3, size 1, 2 or 4 bytes in bits 1 and 0) then the payload,
//! least significant byte first.

/// A stimulus port packet: `port` (0 to 31), `value` of `size` bytes.
pub fn stimulus(port: u8, value: u32, size: u8) -> Vec<u8> {
    let code = match size {
        1 => 1,
        2 => 2,
        4 => 3,
        _ => panic!("itm::stimulus: 1, 2 or 4 bytes"),
    };
    let mut p = vec![(port & 31) << 3 | code];
    p.extend(&value.to_le_bytes()[..usize::from(size)]);
    p
}

/// The synchronisation packet.
pub const SYNC: [u8; 6] = [0, 0, 0, 0, 0, 0x80];

/// The stimulus writes in a byte stream, as (port, value, size); other
/// packets (synchronisation, overflow, timestamps' single bytes) are
/// skipped.
pub fn decode(bytes: &[u8]) -> Vec<(u8, u32, u8)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&header) = bytes.get(i) {
        i += 1;
        let Some(size) = payload_len(header) else {
            continue;
        };
        let Some(payload) = bytes.get(i..i + size) else {
            break;
        };
        let value = payload.iter().rev().fold(0u32, |v, &b| v << 8 | u32::from(b));
        out.push((header >> 3, value, size as u8));
        i += size;
    }
    out
}

/// The bytes after the header of a stimulus write; `None` for another packet.
fn payload_len(header: u8) -> Option<usize> {
    match header & 7 {
        1 => Some(1),
        2 => Some(2),
        3 => Some(4),
        _ => None,
    }
}
