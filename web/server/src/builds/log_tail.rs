//! The end of a log.

/// The last lines of a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogTail<'a> {
    text: &'a str,
}

impl<'a> LogTail<'a> {
    pub fn from_text(text: &'a str) -> Self {
        LogTail { text }
    }

    /// At most `line_count` lines.
    pub fn to_lines(self, line_count: usize) -> String {
        let skipped = self.text.lines().count().saturating_sub(line_count);
        self.text
            .lines()
            .skip(skipped)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_last_lines_stay() {
        assert_eq!(LogTail::from_text("a\nb\nc\n").to_lines(2), "b\nc");
        assert_eq!(LogTail::from_text("a").to_lines(2), "a");
    }
}
