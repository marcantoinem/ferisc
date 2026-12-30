//! The setup of a decoder.

use crate::trace::Row;
use serde_json::Value;

/// The parameters of a decoder's setup: numbers, or choices as text; a
/// number may be text too.
#[derive(Clone, Copy, Debug)]
pub struct DecoderParams<'a>(&'a Value);

impl<'a> DecoderParams<'a> {
    pub fn from_value(setup: &'a Value) -> Self {
        DecoderParams(setup)
    }

    /// 0 when it is absent or no whole number.
    pub fn number(self, key: &str) -> i64 {
        match &self.0[key] {
            Value::Number(number) => number.as_i64().unwrap_or(0),
            Value::String(text) => text.parse().unwrap_or(0),
            _ => 0,
        }
    }

    pub fn row(self, key: &str) -> Row {
        Row::from_id(self.number(key))
    }

    /// The bits of a word: 1 to 32.
    pub fn bit_count(self) -> u32 {
        self.number("bits").clamp(1, 32) as u32
    }

    /// The time of a bit: 2 cycles or more.
    pub fn bit_cycles(self) -> f64 {
        self.number("bit").max(2) as f64
    }

    /// The name of a choice; `null` when it is absent.
    pub fn choice(self, key: &str) -> String {
        match &self.0[key] {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_number_may_be_text() {
        let setup = json!({"a": -1, "b": "12", "c": "x", "d": []});
        let params = DecoderParams::from_value(&setup);
        assert_eq!(
            ["a", "b", "c", "d"].map(|key| params.number(key)),
            [-1, 12, 0, 0]
        );
    }

    #[test]
    fn a_choice_may_be_a_number() {
        let setup = json!({"mode": 3});
        assert_eq!(DecoderParams::from_value(&setup).choice("mode"), "3");
    }
}
