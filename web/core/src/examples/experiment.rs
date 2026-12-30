//! Changes to try.

use serde_json::{Value, json};

/// A change to try on an example, one click; `look` says what to look at.
#[derive(Clone, Debug, PartialEq)]
pub enum Experiment {
    /// The program of a state machine is one step late where a pin moves.
    Late {
        state_machine: u8,
        look: &'static str,
    },
    /// New values, by path in the page's state (`device.bit`).
    Set {
        title: &'static str,
        values: Value,
        look: &'static str,
    },
}

impl Experiment {
    pub fn to_value(&self) -> Value {
        match self {
            Experiment::Late {
                state_machine,
                look,
            } => {
                let title = format!("Make SM{state_machine} one step late");
                json!({"title": title, "late": state_machine, "look": look})
            }
            Experiment::Set {
                title,
                values,
                look,
            } => {
                json!({"title": title, "set": values, "look": look})
            }
        }
    }
}
