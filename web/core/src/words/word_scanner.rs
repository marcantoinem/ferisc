//! The reading of words in a text.

use super::number::Number;

/// Scans a text for numbers and strings; everything else separates them.
pub struct WordScanner<'a> {
    rest: &'a str,
    /// Arrival Usage: the words read so far, in the order of the text.
    words: Vec<u32>,
}

impl<'a> WordScanner<'a> {
    pub fn new(text: &'a str) -> Self {
        WordScanner {
            rest: text,
            words: Vec::new(),
        }
    }

    pub fn scan(mut self) -> Vec<u32> {
        while let Some(first) = self.rest.chars().next() {
            self.scan_from(first);
        }
        self.words
    }
}

impl WordScanner<'_> {
    fn scan_from(&mut self, first: char) {
        match first {
            '\'' | '"' => self.scan_string(first),
            _ if self.starts_number(first) => self.scan_number(),
            _ => self.rest = &self.rest[first.len_utf8()..],
        }
    }

    fn starts_number(&self, first: char) -> bool {
        first.is_ascii_digit()
            || (first == '-' && self.rest[1..].starts_with(|next: char| next.is_ascii_digit()))
    }

    /// A string with no closing quote goes to the end of the text.
    fn scan_string(&mut self, quote: char) {
        let body = &self.rest[1..];
        let (string, rest) = body.split_once(quote).unwrap_or((body, ""));
        self.words.extend(string.chars().map(u32::from));
        self.rest = rest;
    }

    /// Takes every letter, digit and `_` that follows, and gives no word
    /// when they do not read as one number.
    fn scan_number(&mut self) {
        let ends = |c: char| !(c.is_ascii_alphanumeric() || c == '_');
        let end = self.rest[1..]
            .find(ends)
            .map_or(self.rest.len(), |length| length + 1);
        let (number, rest) = self.rest.split_at(end);
        self.words
            .extend(Number::from_text(number).map(Number::to_u32));
        self.rest = rest;
    }
}
