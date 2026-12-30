//! Why a program did not build.

use serde_json::{Value, json};

/// The one error of an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// 0 when it is on no line of the source.
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl Failure {
    /// An error that is on no line of the source.
    pub fn from_message(message: impl Into<String>) -> Self {
        Failure {
            line: 0,
            column: 0,
            message: message.into(),
        }
    }

    /// `{ok: false, errors: [{line, column, message}]}`.
    pub fn to_value(&self) -> Value {
        json!({
            "ok": false,
            "errors": [{ "line": self.line, "column": self.column, "message": self.message }],
        })
    }
}
