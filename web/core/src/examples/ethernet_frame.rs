//! The frame of the Ethernet examples.

/// The CRC-32 of Ethernet, reflected.
const CRC_POLYNOMIAL: u32 = 0xEDB8_8320;

const PREAMBLE: [u8; 7] = [0x55; 7];
const START_OF_FRAME: u8 = 0xD5;
const FCS_BYTES: usize = 4;

/// An Ethernet frame and the check sequence sent with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EthernetFrame {
    /// Arrival Usage: in the order of the wire.
    bytes: Vec<u8>,
    fcs: u32,
}

impl EthernetFrame {
    /// 16 bytes that are all different.
    pub fn example() -> Self {
        let bytes: Vec<u8> = (0..16u8)
            .map(|index| index.wrapping_mul(37).wrapping_add(5))
            .collect();
        EthernetFrame {
            fcs: crc32(&bytes),
            bytes,
        }
    }

    /// The frame with one bit changed on the wire: its check sequence no
    /// longer fits.
    pub fn with_flipped_bit(&self) -> Self {
        let mut flipped = self.clone();
        flipped.bytes[0] ^= 1;
        flipped
    }

    /// The bytes on the wire, as words a person types: preamble, start of
    /// frame, the frame, its check sequence.
    pub fn to_wire_text(&self) -> String {
        let fcs = self.fcs.to_le_bytes();
        let start = PREAMBLE.iter().chain([&START_OF_FRAME]);
        let bytes = start.chain(&self.bytes).chain(&fcs);
        bytes
            .map(|byte| format!("{byte:#04x}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// What the transmitter takes: the bit count minus one, then the frame.
    pub fn to_tx_words(&self) -> Vec<u32> {
        let last_bit = 8 * self.bytes.len() as u32 - 1;
        std::iter::once(last_bit).chain(self.words()).collect()
    }

    /// What the receiver gives: the frame, its check sequence, the word of
    /// the bits left over, the bit count.
    pub fn to_received_text(&self, leftover: &str) -> String {
        let bit_count = 8 * (self.bytes.len() + FCS_BYTES);
        let words = self
            .words()
            .chain([self.fcs])
            .map(|word| format!("{word:#010x}"));
        let end = [leftover.to_string(), bit_count.to_string()];
        words.chain(end).collect::<Vec<_>>().join(" ")
    }
}

impl EthernetFrame {
    /// The frame by words, its first byte the lowest of the first.
    fn words(&self) -> impl Iterator<Item = u32> + '_ {
        let to_word = |bytes: &[u8]| {
            bytes
                .iter()
                .rev()
                .fold(0, |word, &byte| word << 8 | u32::from(byte))
        };
        self.bytes.chunks(4).map(to_word)
    }
}

fn crc32(bytes: &[u8]) -> u32 {
    let with_bit = |crc: u32, _| (crc >> 1) ^ (CRC_POLYNOMIAL * (crc & 1));
    !bytes.iter().fold(!0, |crc, &byte| {
        (0..8).fold(crc ^ u32::from(byte), with_bit)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_sequence_is_the_crc_32_of_ethernet() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn a_flipped_bit_keeps_the_check_sequence() {
        let frame = EthernetFrame::example();
        let flipped = frame.with_flipped_bit();
        assert_eq!(flipped.fcs, frame.fcs);
        assert_ne!(crc32(&flipped.bytes), flipped.fcs);
    }
}
