//! Which bit goes first.

/// Order in which a link sends the bits of a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitOrder {
    LsbFirst,
    MsbFirst,
}

impl BitOrder {
    /// The bits of each byte in this order, the bytes in theirs.
    pub fn to_bits(self, bytes: &[u8]) -> Vec<bool> {
        bytes
            .iter()
            .flat_map(|&byte| self.to_word_bits(u32::from(byte), 8))
            .collect()
    }

    /// The `width` low bits of `word`.
    pub fn to_word_bits(self, word: u32, width: u32) -> Vec<bool> {
        let lsb_first = (0..width).map(|i| (word >> i) & 1 == 1);
        match self {
            BitOrder::LsbFirst => lsb_first.collect(),
            BitOrder::MsbFirst => lsb_first.rev().collect(),
        }
    }
}
