//! What a rule found.

use crate::trace::CycleSpan;
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub is_kept: bool,
    pub text: String,
    /// The first interval out of the limit; none for a count.
    pub miss: Option<CycleSpan>,
}

impl Verdict {
    /// `{ok, text, at, span}`; `span` only with a miss, which starts at `at`.
    pub fn to_value(&self) -> Value {
        match self.miss {
            Some(miss) => json!({
                "ok": self.is_kept, "text": self.text, "at": miss.begin_cycle,
                "span": [miss.begin_cycle, miss.end_cycle],
            }),
            None => json!({"ok": self.is_kept, "text": self.text, "at": null}),
        }
    }
}
