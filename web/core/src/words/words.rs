use super::word_scanner::WordScanner;

const LINE_FEED: u32 = 10;

/// Words that a person reads and types: the content of a FIFO, a device's
/// message, what a check expects. [`from_text`](Self::from_text) reads
/// [`to_source`](Self::to_source) back as the same words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words(
    /// Arrival Usage: in the order of the text.
    Vec<u32>,
);

impl Words {
    pub fn from_values(values: Vec<u32>) -> Self {
        Words(values)
    }

    /// What is neither a number nor a string is left out.
    pub fn from_text(text: &str) -> Self {
        Words(WordScanner::new(text).scan())
    }

    pub fn as_slice(&self) -> &[u32] {
        &self.0
    }

    /// The words as a person would type them: a string for a text of
    /// printable characters, else numbers.
    pub fn to_source(&self) -> String {
        if self.is_text(is_plain_character) {
            return format!(
                "'{}'",
                self.0.iter().map(to_shown_character).collect::<String>()
            );
        }
        self.0
            .iter()
            .map(to_shortest_hex)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The words as a person reads them: hexadecimal, and the text when they
    /// are all characters.
    pub fn to_label(&self) -> String {
        if self.0.is_empty() {
            return "nothing".to_string();
        }
        let digits_count = match self.0.iter().all(|&value| value < 256) {
            true => 2,
            false => 8,
        };
        let numbers: Vec<String> = self
            .0
            .iter()
            .map(|value| format!("{value:0digits_count$x}"))
            .collect();
        if self.is_text(is_shown_character) {
            let text: String = self.0.iter().map(to_shown_character).collect();
            return format!("{}  '{text}'", numbers.join(" "));
        }
        numbers.join(" ")
    }
}

impl Words {
    /// Two words or more, each a character; one alone is more often a number.
    fn is_text(&self, is_character: fn(&u32) -> bool) -> bool {
        self.0.len() > 1 && self.0.iter().all(is_character)
    }
}

/// A character that can stand in a quoted string.
fn is_plain_character(value: &u32) -> bool {
    (32..127).contains(value) && *value != u32::from(b'\'')
}

fn is_shown_character(value: &u32) -> bool {
    (32..127).contains(value) || *value == LINE_FEED
}

fn to_shown_character(value: &u32) -> String {
    match *value {
        LINE_FEED => "\\n".to_string(),
        character => char::from(character as u8).to_string(),
    }
}

fn to_shortest_hex(value: &u32) -> String {
    match value {
        0..256 => format!("{value:#04x}"),
        _ => format!("{value:#010x}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_strings_are_read() {
        let words = Words::from_text("0x41, 66 'hi' -1 0b1010 1_000 \"A\"");
        assert_eq!(
            words.as_slice(),
            [0x41, 66, 104, 105, u32::MAX, 10, 1000, 65]
        );
    }

    #[test]
    fn a_string_with_no_closing_quote_goes_to_the_end() {
        assert_eq!(Words::from_text("1 'a 2").as_slice(), [1, 97, 32, 50]);
    }

    #[test]
    fn what_is_no_word_is_left_out() {
        assert!(Words::from_text("set é - pins 0xzz").as_slice().is_empty());
    }

    #[test]
    fn a_label_shows_the_text() {
        let label = |values: &[u32]| Words::from_values(values.to_vec()).to_label();
        assert_eq!(label(&[]), "nothing");
        assert_eq!(label(&[0x68, 0x69, 10]), "68 69 0a  'hi\\n'");
        assert_eq!(label(&[5, 12]), "05 0c");
        assert_eq!(label(&[0x1234]), "00001234");
    }

    #[test]
    fn the_source_reads_back() {
        let lists: [&[u32]; 6] = [
            &[0x68, 0x69],
            &[0x68, 10],
            &[0x27, 0x27],
            &[5],
            &[0x1234_5678, 1],
            &[],
        ];
        for values in lists {
            let words = Words::from_values(values.to_vec());
            assert_eq!(Words::from_text(&words.to_source()), words);
        }
    }
}
