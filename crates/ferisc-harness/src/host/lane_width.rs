//! How many lanes the host link uses.

/// Lanes of the command byte and of the data words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneWidth {
    Single,
    Quad,
}

impl LaneWidth {
    pub fn from_quad(quad: bool) -> Self {
        match quad {
            false => LaneWidth::Single,
            true => LaneWidth::Quad,
        }
    }

    /// Bits per SCK period.
    pub fn bit_count(self) -> usize {
        match self {
            LaneWidth::Single => 1,
            LaneWidth::Quad => 4,
        }
    }

    /// One bit set for each lane in use.
    pub fn lane_mask(self) -> u32 {
        (1 << self.bit_count()) - 1
    }

    /// The `ui_in` bits the host drives. In single mode D3..D1 are general
    /// inputs and keep their level.
    pub fn pad_mask(self) -> u8 {
        match self {
            LaneWidth::Single => 0b0000_0111,
            LaneWidth::Quad => 0b0011_1111,
        }
    }

    /// Dummy SCK periods of a read, between the command and the first word.
    pub fn dummy_count(self) -> usize {
        match self {
            LaneWidth::Single => 8,
            LaneWidth::Quad => 6,
        }
    }
}
