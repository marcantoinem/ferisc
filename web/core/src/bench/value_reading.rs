//! What a check reads, against what it expects.

use crate::words::Words;
use serde_json::{Value, json};

/// Values that a run gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueReading {
    /// Where they are from.
    pub title: String,
    pub values: Words,
    /// What else is to say of them, or nothing.
    pub remark: String,
}

impl ValueReading {
    pub fn new(title: String, values: Vec<u32>) -> Self {
        ValueReading {
            title,
            values: Words::from_values(values),
            remark: String::new(),
        }
    }

    /// The check of these values: `{ok, title, expected, got, accept, note}`,
    /// `accept` being what `expect` becomes when the person accepts them.
    pub fn to_check(&self, expected: &Words) -> Value {
        let difference = difference_text(self.values.as_slice(), expected.as_slice());
        let remark = Some(self.remark.clone()).filter(|remark| !remark.is_empty());
        let notes: Vec<String> = difference.into_iter().chain(remark).collect();
        json!({
            "ok": self.values == *expected, "title": self.title, "expected": expected.to_label(),
            "got": self.values.to_label(), "accept": self.values.to_source(),
            "note": notes.join(", "),
        })
    }
}

/// A frame with an error has no value: it fails the check when a value is
/// missing for it, and is only a remark when it is not (a DMX break).
fn difference_text(got: &[u32], expected: &[u32]) -> Option<String> {
    if got == expected {
        return None;
    }
    let differs = got
        .iter()
        .zip(expected)
        .position(|(got, expected)| got != expected);
    match (differs, got.len().checked_sub(expected.len())) {
        (Some(index), _) => Some(format!("differs at #{}", index + 1)),
        (None, None) => Some(format!("{} of {} received", got.len(), expected.len())),
        (None, Some(more)) => Some(format!("{more} more than expected")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(got: &[u32], expected: &str, remark: &str) -> Value {
        let reading = ValueReading::new("RX FIFO 0".to_string(), got.to_vec());
        let reading = ValueReading {
            remark: remark.to_string(),
            ..reading
        };
        reading.to_check(&Words::from_text(expected))
    }

    #[test]
    fn the_values_expected_pass() {
        let checked = check(&[5, 12], "5 12", "a remark");
        assert_eq!(
            (&checked["ok"], &checked["note"]),
            (&json!(true), &json!("a remark"))
        );
    }

    #[test]
    fn a_note_says_where_they_differ() {
        let cases = [
            ("5 13 3", "differs at #2"),
            ("5 12 3", "2 of 3 received"),
            ("5", "1 more than expected"),
        ];
        for (expected, note) in cases {
            let checked = check(&[5, 12], expected, "");
            assert_eq!(
                (&checked["ok"], &checked["note"]),
                (&json!(false), &json!(note))
            );
        }
    }

    #[test]
    fn a_remark_follows_the_difference() {
        assert_eq!(
            check(&[5], "", "late")["note"],
            "1 more than expected, late"
        );
    }
}
