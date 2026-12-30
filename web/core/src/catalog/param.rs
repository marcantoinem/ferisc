//! A parameter in the page's forms.

use serde_json::{Value, json};

/// What a person gives for a parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamKind {
    /// A one-bit trace row.
    Row,
    /// A one-bit trace row, or none.
    OptionalRow,
    /// A GPIO the chip reads, 0 to 12.
    Pin(u32),
    Number(u32),
    /// Words: `0x41, 66, 'hi'`.
    Text(&'static str),
    /// One of a list, the first unless another is given.
    Choice(&'static [&'static str]),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: ParamKind,
}

impl Param {
    pub fn new(key: &'static str, label: &'static str, kind: ParamKind) -> Self {
        Param { key, label, kind }
    }

    /// `{key, label, kind, value}`, `value` being the default.
    pub fn to_value(&self) -> Value {
        let (key, label) = (self.key, self.label);
        match self.kind {
            ParamKind::Row => json!({"key": key, "label": label, "kind": "row"}),
            ParamKind::OptionalRow => {
                json!({"key": key, "label": label, "kind": "row", "optional": true, "value": -1})
            }
            ParamKind::Pin(value) => {
                json!({"key": key, "label": label, "kind": "pin", "value": value})
            }
            ParamKind::Number(value) => {
                json!({"key": key, "label": label, "kind": "num", "value": value})
            }
            ParamKind::Text(value) => {
                json!({"key": key, "label": label, "kind": "text", "value": value})
            }
            ParamKind::Choice(names) => {
                json!({"key": key, "label": label, "kind": names, "value": names[0]})
            }
        }
    }
}
