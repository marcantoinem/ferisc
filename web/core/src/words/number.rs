//! One number.

/// A 32-bit number, read from the text a person types and written as the
/// console, the checks and the frames show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Number(u32);

impl Number {
    pub fn from_value(value: u32) -> Self {
        Number(value)
    }

    /// Decimal (maybe negative), `0x..` or `0b..`, in either case, with `_`
    /// anywhere; `None` for anything else, or over 32 bits.
    pub fn from_text(text: &str) -> Option<Self> {
        let digits = text.trim().replace('_', "").to_ascii_lowercase();
        if let Some(hexadecimal) = digits.strip_prefix("0x") {
            return u32::from_str_radix(hexadecimal, 16).ok().map(Number);
        }
        if let Some(binary) = digits.strip_prefix("0b") {
            return u32::from_str_radix(binary, 2).ok().map(Number);
        }
        if let Some(magnitude) = digits.strip_prefix('-') {
            return magnitude
                .parse()
                .ok()
                .map(|value: u32| Number(value.wrapping_neg()));
        }
        digits.parse().ok().map(Number)
    }

    pub fn to_u32(self) -> u32 {
        self.0
    }

    /// `0x2a`.
    pub fn to_hex_byte(self) -> String {
        format!("{:#04x}", self.0)
    }

    /// `0x002a`.
    pub fn to_hex_half_word(self) -> String {
        format!("{:#06x}", self.0)
    }

    /// `0x0000002a`.
    pub fn to_hex_word(self) -> String {
        format!("{:#010x}", self.0)
    }

    /// `'H'` for a printable ASCII character, else nothing.
    pub fn to_quoted_character(self) -> String {
        match self.0 {
            32..127 => format!("'{}'", char::from(self.0 as u8)),
            _ => String::new(),
        }
    }

    /// `48 'H'`, or `0a` when it is no printable character.
    pub fn to_byte_label(self) -> String {
        format!("{:02x} {}", self.0, self.to_quoted_character())
            .trim_end()
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_base_is_read() {
        let cases = [
            ("66", 66),
            ("1_000", 1000),
            ("-1", u32::MAX),
            ("0X41", 0x41),
            (" 0b1010 ", 10),
        ];
        for (text, value) in cases {
            assert_eq!(Number::from_text(text), Some(Number(value)), "{text}");
        }
    }

    #[test]
    fn what_is_no_number_is_refused() {
        for text in ["", "0x", "0b2", "-", "4294967296", "x"] {
            assert_eq!(Number::from_text(text), None, "{text}");
        }
    }

    #[test]
    fn a_label_quotes_a_printable_character() {
        assert_eq!(Number(0x48).to_byte_label(), "48 'H'");
        assert_eq!(Number(0x0A).to_byte_label(), "0a");
    }

    #[test]
    fn hexadecimal_is_padded_to_the_size() {
        let number = Number(0x2A);
        assert_eq!(
            [
                number.to_hex_byte(),
                number.to_hex_half_word(),
                number.to_hex_word()
            ],
            ["0x2a", "0x002a", "0x0000002a"]
        );
    }
}
