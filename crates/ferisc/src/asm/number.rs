//! Numbers in assembler text.

/// A number written in decimal, `0x` hexadecimal or `0b` binary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Number(u32);

impl Number {
    pub fn from_text(text: &str) -> Result<Number, String> {
        let text = text.trim();
        let (digits, radix) = match text.as_bytes() {
            [b'0', b'x', ..] => (&text[2..], 16),
            [b'0', b'b', ..] => (&text[2..], 2),
            _ => (text, 10),
        };
        u32::from_str_radix(digits, radix)
            .map(Number)
            .map_err(|_| format!("expected a number, got `{text}`"))
    }

    pub fn as_u32(self) -> u32 {
        self.0
    }

    /// The number when it is at most `max`; `what` names it in the message.
    pub fn at_most(self, max: u8, what: &str) -> Result<u8, String> {
        u8::try_from(self.0)
            .ok()
            .filter(|&value| value <= max)
            .ok_or_else(|| format!("{what} must be at most {max}, got {}", self.0))
    }
}
