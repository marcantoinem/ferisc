//! Which bit of a word comes first.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordOrder {
    LeastSignificantFirst,
    MostSignificantFirst,
}

impl WordOrder {
    /// The names of the orders in the page.
    pub const NAMES: [&'static str; 2] = ["lsb first", "msb first"];

    /// An order by its name; the least significant bit first for another
    /// name.
    pub fn from_name(name: &str) -> Self {
        match name.starts_with("msb") {
            true => WordOrder::MostSignificantFirst,
            false => WordOrder::LeastSignificantFirst,
        }
    }

    /// The bit of a word of `bit_count` bits that comes at `position`.
    pub fn bit_index(self, position: u32, bit_count: u32) -> u32 {
        match self {
            WordOrder::LeastSignificantFirst => position,
            WordOrder::MostSignificantFirst => bit_count - 1 - position,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_bit_follows_the_order() {
        let first = WordOrder::NAMES.map(|name| WordOrder::from_name(name).bit_index(0, 8));
        assert_eq!(first, [0, 7]);
    }
}
