//! The setup of a device.

use crate::words::{Number, Words};
use serde_json::Value;

/// The parameters of a device's setup: numbers, choices and words, all of
/// which may be text.
#[derive(Clone, Copy, Debug)]
pub struct DeviceParams<'a>(&'a Value);

impl<'a> DeviceParams<'a> {
    pub fn from_value(setup: &'a Value) -> Self {
        DeviceParams(setup)
    }

    /// 0 when it is absent or no number; cut to 32 bits.
    pub fn number(self, key: &str) -> u32 {
        match &self.0[key] {
            Value::Number(number) => number.as_u64().unwrap_or(0) as u32,
            Value::String(text) => Number::from_text(text).map_or(0, Number::to_u32),
            _ => 0,
        }
    }

    /// The name of a choice; `null` when it is absent.
    pub fn choice(self, key: &str) -> String {
        match &self.0[key] {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        }
    }

    pub fn words(self, key: &str) -> Words {
        Words::from_text(&self.choice(key))
    }

    /// The low byte of each word.
    pub fn bytes(self, key: &str) -> Vec<u32> {
        self.words(key)
            .as_slice()
            .iter()
            .map(|word| word & 0xFF)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_number_may_be_text() {
        let setup = json!({"a": 3, "b": "0x10", "c": "x", "d": -1, "e": null});
        let params = DeviceParams::from_value(&setup);
        assert_eq!(
            ["a", "b", "c", "d", "e"].map(|key| params.number(key)),
            [3, 16, 0, 0, 0]
        );
    }

    #[test]
    fn words_may_be_one_number() {
        let setup = json!({"data": 300});
        assert_eq!(DeviceParams::from_value(&setup).bytes("data"), [300 & 0xFF]);
    }
}
