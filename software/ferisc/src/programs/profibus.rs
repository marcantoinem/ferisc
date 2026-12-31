//! PROFIBUS DP telegrams (FDL, IEC 61158): UART 8E1 on RS-485 at 9.6
//! kbit/s to 12 Mbit/s (`rs485::tx` or `uart::tx_frame(.., 9, 1)` and
//! `uart::rx_frame(.., 9, ..)` with even parity). Variable-length
//! telegrams (SD2): 0x68, LE, LEr, 0x68, DA, SA, FC, data, FCS (sum of DA
//! to the data modulo 256), 0x16; short acknowledgement SC 0xE5.

/// Start delimiters, end delimiter and the short acknowledgement.
pub const SD1: u8 = 0x10;
pub const SD2: u8 = 0x68;
pub const ED: u8 = 0x16;
pub const SC: u8 = 0xE5;

/// An SD2 telegram from `source` to `destination`.
pub fn sd2(destination: u8, source: u8, fc: u8, data: &[u8]) -> Vec<u8> {
    let le = 3 + data.len() as u8;
    let mut t = vec![SD2, le, le, SD2, destination, source, fc];
    t.extend_from_slice(data);
    let fcs = t[4..].iter().fold(0u8, |s, &b| s.wrapping_add(b));
    t.extend([fcs, ED]);
    t
}

/// (destination, source, FC, data) of an SD2 telegram whose lengths,
/// delimiters and FCS are right.
pub fn parse_sd2(t: &[u8]) -> Option<(u8, u8, u8, &[u8])> {
    let le = usize::from(*t.get(1)?);
    if t.len() < le + 6 || t[0] != SD2 || t[3] != SD2 || t[2] != t[1] || le < 3 || t[le + 5] != ED {
        return None;
    }
    let fcs = t[4..4 + le].iter().fold(0u8, |s, &b| s.wrapping_add(b));
    (fcs == t[4 + le]).then(|| (t[4], t[5], t[6], &t[7..4 + le]))
}
