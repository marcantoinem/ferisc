//! What the host queues.

use serde_json::{Value, json};

/// Words for the TX FIFO of a state machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TxQueue {
    pub state_machine: u8,
    pub words: Vec<u32>,
}

impl TxQueue {
    pub fn to_value(&self) -> Value {
        json!({"sm": self.state_machine, "words": self.words})
    }
}
