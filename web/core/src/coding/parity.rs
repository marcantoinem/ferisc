//! The parity bit.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parity {
    /// No parity bit.
    None,
    Even,
    Odd,
}

impl Parity {
    /// A parity by its name in the page; even for another name.
    pub fn from_name(name: &str) -> Self {
        match name {
            "none" => Parity::None,
            "odd" => Parity::Odd,
            _ => Parity::Even,
        }
    }

    /// The bit that follows a value; `None` when there is none.
    pub fn bit_of(self, value: u32) -> Option<u32> {
        match self {
            Parity::None => None,
            Parity::Even => Some(value.count_ones() & 1),
            Parity::Odd => Some(value.count_ones() & 1 ^ 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bit_makes_the_count_of_ones_even_or_odd() {
        let bits = ["none", "even", "odd"].map(|name| Parity::from_name(name).bit_of(0b111));
        assert_eq!(bits, [None, Some(1), Some(0)]);
    }
}
