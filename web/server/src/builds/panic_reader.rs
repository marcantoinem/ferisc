//! Programs that panic while they build.

use super::failure::Failure;
use super::log_tail::LogTail;

/// Lines of a log that says no panic.
const LOG_LINE_COUNT: usize = 20;

/// Reads what a program that failed printed, a failed `assert!` above all.
pub struct PanicReader {
    /// Lines of the page's source: those after are the appended call.
    source_line_count: usize,
}

impl PanicReader {
    pub fn new(source_line_count: usize) -> Self {
        PanicReader { source_line_count }
    }

    /// The panic at its line of the source; one elsewhere says where.
    pub fn read(&self, log: &str) -> Failure {
        // thread 'main' panicked at src/program.rs:12:5:
        // message
        let mut lines = log.lines();
        let Some(place) = lines.find_map(|line| line.split("panicked at ").nth(1)) else {
            let tail = LogTail::from_text(log).to_lines(LOG_LINE_COUNT);
            return Failure::from_message(format!("the program failed:\n{tail}"));
        };
        let place = place.trim_end_matches(':');
        let message: Vec<&str> = lines
            .take_while(|line| !line.starts_with("note:"))
            .collect();
        let message = message.join("\n");
        match self.source_position(place) {
            Some((line, column)) => Failure {
                line,
                column,
                message,
            },
            None => Failure::from_message(format!("{message} (at {place})")),
        }
    }
}

impl PanicReader {
    /// The line and the column of `file:line:column` in the page's source.
    fn source_position(&self, place: &str) -> Option<(usize, usize)> {
        let position = place.strip_prefix("src/program.rs:")?;
        let (line, column) = position.split_once(':')?;
        let line = line
            .parse()
            .ok()
            .filter(|line| (1..=self.source_line_count).contains(line))?;
        Some((line, column.parse().ok()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(place: &str) -> Failure {
        let log = format!(
            "\nthread 'main' panicked at {place}:\nblink: half of\n1 to 32 steps\nnote: run with `RUST_BACKTRACE=1`\n"
        );
        PanicReader::new(20).read(&log)
    }

    #[test]
    fn a_panic_points_at_its_line() {
        let message = "blink: half of\n1 to 32 steps".to_string();
        assert_eq!(
            read("src/program.rs:12:5"),
            Failure {
                line: 12,
                column: 5,
                message
            }
        );
    }

    #[test]
    fn a_panic_elsewhere_says_where() {
        for place in ["/x/builder.rs:3:1", "src/program.rs:21:5"] {
            let failure = read(place);
            assert_eq!(failure.line, 0);
            assert!(
                failure.message.ends_with(&format!("steps (at {place})")),
                "{failure:?}"
            );
        }
    }

    #[test]
    fn a_failure_with_no_panic_gives_the_log() {
        let failure = PanicReader::new(20).read("memory allocation failed\n");
        assert_eq!(
            failure.message,
            "the program failed:\nmemory allocation failed"
        );
    }
}
