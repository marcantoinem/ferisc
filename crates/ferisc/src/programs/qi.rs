//! Qi wireless power, the receiver's packets to the transmitter: load
//! modulation at 2 kbit/s in the code of [`bmc`](super::bmc), sent with
//! [`spdif::tx`](super::spdif::tx) driving the modulation switch
//! (`bmc::encode`), read by [`bmc::rx`](super::bmc::rx) from a transmitter's
//! demodulator. Bytes are 11 bits (a start 0, 8 data bits least significant
//! first, odd parity, a stop 1) after a preamble of 11 to 25 ones; a packet is
//! a header, the message and a checksum (the XOR of header and message).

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
    while i + 4 < bits.len() {
        let packet = packet_at_start(&bits[i..]);
        // 4 ones, then 11 bits for the header, each message byte and the checksum.
        i += packet.as_ref().map_or(1, |(_, message)| 4 + 11 * (message.len() + 2));
        packets.extend(packet);
    }
    packets
}

/// The packet whose last 4 preamble bits start `bits`.
fn packet_at_start(bits: &[bool]) -> Option<(u8, Vec<u8>)> {
    let (ones, characters) = bits.split_at_checked(4)?;
    if ones.contains(&false) {
        return None;
    }
    let header = byte_at(characters, 0)?;
    let n = message_len(header);
    let mut message: Vec<u8> = (1..=n + 1).map(|k| byte_at(characters, k)).collect::<Option<_>>()?;
    let checksum = message.pop()?;
    (message.iter().fold(header, |c, &b| c ^ b) == checksum).then_some((header, message))
}

/// The byte of character `index`: start bit 0, 8 bits, odd parity, stop bit 1.
fn byte_at(characters: &[bool], index: usize) -> Option<u8> {
    let b = characters.get(11 * index..11 * (index + 1))?;
    let value = (0..8).fold(0u8, |v, k| v | u8::from(b[1 + k]) << k);
    (!b[0] && b[10] && b[9] == value.count_ones().is_multiple_of(2)).then_some(value)
}
