//! What an MDIO controller asks.

/// A clause 22 frame, without its preamble and start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MdioFrame {
    pub op: u8,
    pub phy: u8,
    pub register: u8,
    /// The word on the line, whoever drives it.
    pub data: u16,
}

impl MdioFrame {
    pub const WRITE: u8 = 0b01;
    pub const READ: u8 = 0b10;
    /// Bits from the start of frame to the end of the register number.
    pub(super) const ADDRESSED_BITS: usize = 14;
    /// Bits from the start of frame to the end of the data.
    pub(super) const BITS: usize = 32;

    /// Reads the bits since the start of frame. Those that have not come yet
    /// read as 0.
    pub(super) fn from_bits(bits: &[bool]) -> Self {
        let bit = |i: usize| u32::from(bits.get(i).copied().unwrap_or(false));
        let word = (0..Self::BITS).fold(0, |word, i| word << 1 | bit(i));
        MdioFrame {
            op: (word >> 28 & 0b11) as u8,
            phy: (word >> 23 & 0b1_1111) as u8,
            register: (word >> 18 & 0b1_1111) as u8,
            data: word as u16,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BitOrder;

    /// Start 01, op, five bits of PHY, five of register, turnaround 10, data.
    const WRITE: u32 = 0b01_01_00001_00100_10 << 16 | 0x01E1;

    #[test]
    fn fields_are_where_clause_22_puts_them() {
        let frame = MdioFrame::from_bits(&BitOrder::MsbFirst.to_word_bits(WRITE, 32));
        let expected = MdioFrame {
            op: MdioFrame::WRITE,
            phy: 1,
            register: 4,
            data: 0x01E1,
        };
        assert_eq!(frame, expected);
    }

    #[test]
    fn a_partial_frame_has_its_address() {
        let bits = BitOrder::MsbFirst.to_word_bits(WRITE, 32);
        let frame = MdioFrame::from_bits(&bits[..MdioFrame::ADDRESSED_BITS]);
        assert_eq!((frame.phy, frame.register, frame.data), (1, 4, 0));
    }
}
