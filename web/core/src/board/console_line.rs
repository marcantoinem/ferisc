//! What the console prints.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ConsoleLineKind {
    #[serde(rename = "")]
    Plain,
    #[serde(rename = "note")]
    Note,
    #[serde(rename = "bad")]
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ConsoleLine {
    pub text: String,
    #[serde(rename = "cls")]
    pub kind: ConsoleLineKind,
}

impl ConsoleLine {
    pub fn plain(text: impl Into<String>) -> Self {
        ConsoleLine {
            text: text.into(),
            kind: ConsoleLineKind::Plain,
        }
    }

    pub fn note(text: impl Into<String>) -> Self {
        ConsoleLine {
            text: text.into(),
            kind: ConsoleLineKind::Note,
        }
    }

    pub fn error(text: impl Into<String>) -> Self {
        ConsoleLine {
            text: text.into(),
            kind: ConsoleLineKind::Error,
        }
    }
}
