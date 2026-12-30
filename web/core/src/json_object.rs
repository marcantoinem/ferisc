//! Reading the page's JSON.

use crate::chip::Breakpoint;
use serde_json::Value;

/// A JSON object of the page, read leniently: a field that is absent or of
/// another type reads as its default, and anything but an object has no
/// field.
#[derive(Clone, Copy, Debug)]
pub struct JsonObject<'a>(&'a Value);

impl<'a> JsonObject<'a> {
    pub fn from_value(value: &'a Value) -> Self {
        JsonObject(value)
    }

    pub fn value(self, key: &str) -> &'a Value {
        &self.0[key]
    }

    pub fn object(self, key: &str) -> JsonObject<'a> {
        JsonObject(&self.0[key])
    }

    /// 0 when it is not a whole number, or a negative one.
    pub fn number(self, key: &str) -> u64 {
        self.number_or(key, 0)
    }

    pub fn number_or(self, key: &str, default: u64) -> u64 {
        self.0[key].as_u64().unwrap_or(default)
    }

    pub fn text(self, key: &str) -> &'a str {
        self.0[key].as_str().unwrap_or_default()
    }

    pub fn items(self, key: &str) -> impl Iterator<Item = &'a Value> + use<'a> {
        self.0[key].as_array().into_iter().flatten()
    }

    pub fn objects(self, key: &str) -> impl Iterator<Item = JsonObject<'a>> + use<'a> {
        self.items(key).map(JsonObject)
    }

    /// The numbers of a list, one that is not a number read as 0, each cut
    /// to 32 bits.
    pub fn numbers(self, key: &str) -> impl Iterator<Item = u32> + use<'a> {
        self.items(key)
            .map(|item| item.as_u64().unwrap_or(0) as u32)
    }

    /// The field `sm`, a state machine from 0 to 3.
    pub fn state_machine(self) -> u8 {
        self.number("sm") as u8 & 3
    }

    /// The field `breakpoint`: `[state machine, address]`.
    pub fn breakpoint(self) -> Option<Breakpoint> {
        let pair = self.0["breakpoint"].as_array()?;
        let number = |index: usize| pair[index].as_u64().unwrap_or(0) as u8;
        Some(Breakpoint {
            state_machine: number(0),
            address: number(1),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_field_of_another_type_reads_as_its_default() {
        let value = json!({"text": 3, "number": "3", "items": 1, "breakpoint": null});
        let object = JsonObject::from_value(&value);
        assert_eq!(object.text("text"), "");
        assert_eq!(object.number_or("number", 7), 7);
        assert_eq!(object.items("items").count(), 0);
        assert_eq!(object.breakpoint(), None);
    }

    #[test]
    fn a_state_machine_wraps_at_four() {
        let value = json!({"sm": 6});
        assert_eq!(JsonObject::from_value(&value).state_machine(), 2);
    }

    #[test]
    fn a_breakpoint_is_a_pair() {
        let value = json!({"breakpoint": [1, 12]});
        let breakpoint = JsonObject::from_value(&value).breakpoint();
        assert_eq!(
            breakpoint,
            Some(Breakpoint {
                state_machine: 1,
                address: 12
            })
        );
    }
}
