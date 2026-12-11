//! SMBus and PMBus transactions with packet error checking (PEC, a CRC-8
//! over every byte of the transaction, address bytes included) on
//! [`i2c::controller`](super::i2c::controller): these helpers build its
//! words. The controller returns one word per byte; [`read_byte`]
//! extracts the byte of a read.

use super::i2c;

/// CRC-8 of SMBus PEC: polynomial x^8 + x^2 + x + 1, initial value 0.
pub fn pec(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |mut crc, &b| {
        crc ^= b;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { crc << 1 ^ 0x07 } else { crc << 1 };
        }
        crc
    })
}

/// Write Byte (or Word, with two data bytes) with PEC: address, command,
/// data, PEC.
pub fn write(address: u8, command: u8, data: &[u8]) -> Vec<u32> {
    let mut bytes = vec![address << 1, command];
    bytes.extend_from_slice(data);
    bytes.push(pec(&bytes));
    let n = bytes.len();
    bytes.iter().enumerate().map(|(i, &b)| i2c::write(i == 0, b, i + 1 == n)).collect()
}

/// Read Byte (`count` 1) or Read Word (2) with PEC: address, command,
/// repeated start, address with read, the data bytes and the PEC byte,
/// the last one not acknowledged.
pub fn read(address: u8, command: u8, count: usize) -> Vec<u32> {
    let mut words = vec![
        i2c::write(true, address << 1, false),
        i2c::write(false, command, false),
        i2c::write(true, address << 1 | 1, false),
    ];
    for i in 0..=count {
        words.push(i2c::read(i == count, i == count));
    }
    words
}

/// The byte of a controller word from a read.
pub const fn read_byte(word: u32) -> u8 {
    (word >> 1) as u8
}

/// Checks the PEC of a read: the bytes of [`read`]'s transaction as the
/// controller returned them (all `3 + count + 1` words); the data if the
/// PEC matches.
pub fn check_read(address: u8, command: u8, words: &[u32]) -> Option<Vec<u8>> {
    let (data, pec_word) = words[3..].split_at(words.len() - 4);
    let data: Vec<u8> = data.iter().map(|&w| read_byte(w)).collect();
    let mut all = vec![address << 1, command, address << 1 | 1];
    all.extend_from_slice(&data);
    (pec(&all) == read_byte(pec_word[0])).then_some(data)
}
