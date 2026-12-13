//! Qi wireless power, the receiver's packets to the transmitter: load
//! modulation at 2 kbit/s in differential bi-phase code (a transition at
//! every bit boundary, another in the middle of a 1), the same code as
//! [`bmc`](super::bmc): sent with [`spdif::tx`](super::spdif::tx) driving
//! the modulation switch (`bmc::encode`), read by [`bmc::rx`](super::bmc::rx)
//! from a transmitter's demodulator. Bytes are 11 bits (a start 0, 8 data
//! bits least significant first, odd parity, a stop 1) after a preamble of
//! 11 to 25 ones; a packet is a header, the message and a checksum (the
//! XOR of header and message).

/// Packet headers.
pub const SIGNAL_STRENGTH: u8 = 0x01;
pub const END_POWER_TRANSFER: u8 = 0x02;
pub const CONTROL_ERROR: u8 = 0x03;
pub const RECEIVED_POWER: u8 = 0x04;
pub const CONFIGURATION: u8 = 0x51;

/// The bits of a packet with `preamble` ones (11 to 25).
pub fn bits(header: u8, message: &[u8], preamble: usize) -> Vec<bool> {
    let mut bits = vec![true; preamble];
    let checksum = message.iter().fold(header, |c, &b| c ^ b);
    for byte in std::iter::once(header).chain(message.iter().copied()).chain(std::iter::once(checksum)) {
        bits.push(false);
        bits.extend((0..8).map(|i| byte >> i & 1 == 1));
        bits.push(byte.count_ones() % 2 == 0);
        bits.push(true);
    }
    bits
}

/// The size of a packet's message from its header.
pub const fn message_len(header: u8) -> usize {
    match header {
        0x00..=0x1F => 1,
        0x20..=0x7F => 2 + ((header as usize - 0x20) >> 4),
        _ => 8 + ((header as usize - 0x80) >> 3),
    }
}

/// The packets in a bit stream, as (header, message): each after at least
/// 4 ones and a start bit, with good parity, stop bits and checksum.
pub fn decode(bits: &[bool]) -> Vec<(u8, Vec<u8>)> {
    let mut packets = Vec::new();
    let mut i = 0;
    let byte_at = |at: usize| -> Option<u8> {
        let b = bits.get(at..at + 11)?;
        let value = (0..8).fold(0u8, |v, k| v | u8::from(b[1 + k]) << k);
        (!b[0] && b[10] && b[9] == (value.count_ones() % 2 == 0)).then_some(value)
    };
    while i + 4 < bits.len() {
        if bits[i..i + 4].iter().all(|&b| b) && !bits[i + 4] {
            let start = i + 4;
            if let Some(header) = byte_at(start) {
                let n = message_len(header);
                let bytes: Option<Vec<u8>> = (1..=n + 1).map(|k| byte_at(start + 11 * k)).collect();
                if let Some(bytes) = bytes {
                    let (message, checksum) = bytes.split_at(n);
                    if message.iter().fold(header, |c, &b| c ^ b) == checksum[0] {
                        packets.push((header, message.to_vec()));
                        i = start + 11 * (n + 2);
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    packets
}
