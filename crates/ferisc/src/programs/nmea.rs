//! NMEA 0183 sentences (GPS and marine instruments): ASCII lines at 4800
//! baud 8N1 (`uart::tx` and `uart::rx`, 9600 or more on GPS modules),
//! `$`, talker and type, comma-separated fields, `*`, the XOR checksum of
//! the characters between `$` and `*` in two hex digits, CR LF.

/// The XOR of the characters of a sentence's body (between `$` and `*`).
pub fn checksum(body: &str) -> u8 {
    body.bytes().fold(0, |c, b| c ^ b)
}

/// A whole sentence from its body (`GPGGA,123519,...`).
pub fn sentence(body: &str) -> String {
    format!("${body}*{:02X}\r\n", checksum(body))
}

/// The fields of a sentence (talker and type first), if its checksum
/// matches.
pub fn parse(line: &str) -> Option<Vec<&str>> {
    let line = line.trim_end_matches(['\r', '\n']);
    let (body, sum) = line.strip_prefix('$')?.split_once('*')?;
    (u8::from_str_radix(sum, 16).ok()? == checksum(body)).then(|| body.split(',').collect())
}
