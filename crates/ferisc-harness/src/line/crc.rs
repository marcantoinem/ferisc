//! Bit-serial CRC.

/// A CRC of up to 32 bits, as its shift register: bits go in as they are on
/// the line, and nothing is reflected or inverted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crc {
    /// Width of the register.
    pub bit_count: u32,
    /// The polynomial without its leading term.
    pub poly: u32,
    /// The register before the first bit.
    pub init: u32,
}

impl Crc {
    /// CRC-15 of CAN.
    pub const CAN: Crc = Crc {
        bit_count: 15,
        poly: 0x4599,
        init: 0,
    };
    /// CRC-8 of 1-Wire (Dallas/Maxim).
    pub const ONE_WIRE: Crc = Crc {
        bit_count: 8,
        poly: 0x31,
        init: 0,
    };
    /// CRC-16 of USB data packets.
    pub const USB: Crc = Crc {
        bit_count: 16,
        poly: 0x8005,
        init: 0xFFFF,
    };
    /// CRC-16 of HDLC (X-25).
    pub const HDLC: Crc = Crc {
        bit_count: 16,
        poly: 0x1021,
        init: 0xFFFF,
    };
    /// CRC-32 of IEEE 802.3.
    pub const ETHERNET: Crc = Crc {
        bit_count: 32,
        poly: 0x04C1_1DB7,
        init: 0xFFFF_FFFF,
    };

    /// The byte that follows `bytes` on a 1-Wire bus.
    pub fn one_wire(bytes: &[u8]) -> u8 {
        let bits = super::BitOrder::LsbFirst.to_bits(bytes);
        (Self::ONE_WIRE.remainder(&bits) as u8).reverse_bits()
    }

    /// The register after `bits`.
    pub fn remainder(self, bits: &[bool]) -> u32 {
        bits.iter()
            .fold(self.init, |register, &bit| self.shifted(register, bit))
    }

    /// The register after `bits`, inverted and most significant bit first:
    /// what USB, HDLC and Ethernet send after the data.
    pub fn check_bits(self, bits: &[bool]) -> Vec<bool> {
        super::BitOrder::MsbFirst.to_word_bits(!self.remainder(bits), self.bit_count)
    }

    /// [`check_bits`](Self::check_bits) as the number that a link with the
    /// least significant bit first carries.
    pub fn reflected_check(self, bits: &[bool]) -> u32 {
        (!self.remainder(bits)).reverse_bits() >> (32 - self.bit_count)
    }
}

impl Crc {
    /// The register one bit later.
    fn shifted(self, register: u32, bit: bool) -> u32 {
        let mask = u32::MAX >> (32 - self.bit_count);
        let feedback = (register >> (self.bit_count - 1) & 1 == 1) != bit;
        (register << 1 & mask) ^ (self.poly * u32::from(feedback))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BitOrder;

    /// Catalogue check values are given over this text.
    const TEXT: &[u8] = b"123456789";

    #[test]
    fn can_sends_the_remainder() {
        let bits = BitOrder::MsbFirst.to_bits(TEXT);
        assert_eq!(Crc::CAN.remainder(&bits), 0x059E);
    }

    #[test]
    fn one_wire_matches_the_catalogue() {
        assert_eq!(Crc::one_wire(TEXT), 0xA1);
    }

    /// These CRCs are sent inverted, highest term first, which the catalogue
    /// shows bit-reversed: X-25 for HDLC, 0xCBF43926 for Ethernet and zip.
    #[test]
    fn reflected_crcs_match_the_catalogue() {
        let bits = BitOrder::LsbFirst.to_bits(TEXT);
        assert_eq!(Crc::USB.reflected_check(&bits), 0xB4C8);
        assert_eq!(Crc::HDLC.reflected_check(&bits), 0x906E);
        assert_eq!(Crc::ETHERNET.reflected_check(&bits), 0xCBF4_3926);
    }

    /// The USB specification's example: a token for address 0x15, endpoint
    /// 0xE has the CRC-5 0x17.
    #[test]
    fn usb_token_example() {
        let token = Crc {
            bit_count: 5,
            poly: 0x05,
            init: 0x1F,
        };
        let address = BitOrder::LsbFirst.to_word_bits(0x15, 7);
        let endpoint = BitOrder::LsbFirst.to_word_bits(0xE, 4);
        let check = BitOrder::MsbFirst.to_word_bits(0x17, 5);
        assert_eq!(token.check_bits(&[address, endpoint].concat()), check);
    }
}
