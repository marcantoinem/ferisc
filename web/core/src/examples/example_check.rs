//! What an example's run should give.

use crate::contract::ContractText;
use ferisc::Program;
use ferisc::timing::Timing;
use serde_json::{Value, json};

/// A check of the test bench (see [`bench`](crate::bench)).
#[derive(Clone, Debug, PartialEq)]
pub enum ExampleCheck {
    Frames {
        decoder: usize,
        expect: String,
    },
    Rx {
        state_machine: u8,
        /// `word`, `top` or `low`.
        field: &'static str,
        expect: String,
    },
    Wave {
        row: i64,
        expect: String,
    },
    Memory {
        expect: String,
    },
    /// The state machine keeps the timing that `program` has as shipped.
    Contract {
        state_machine: u8,
        program: Program,
    },
    Timing {
        row: i64,
        expect: String,
    },
}

impl ExampleCheck {
    pub fn to_value(&self) -> Value {
        match self {
            ExampleCheck::Frames { decoder, expect } => {
                json!({"kind": "frames", "decoder": decoder, "expect": expect})
            }
            ExampleCheck::Rx {
                state_machine,
                field,
                expect,
            } => {
                json!({"kind": "rx", "sm": state_machine, "field": field, "expect": expect})
            }
            ExampleCheck::Wave { row, expect } => {
                json!({"kind": "wave", "row": row, "expect": expect})
            }
            ExampleCheck::Memory { expect } => json!({"kind": "memory", "expect": expect}),
            ExampleCheck::Contract {
                state_machine,
                program,
            } => {
                let text = ContractText::from_timing(&Timing::from_program(program));
                json!({"kind": "contract", "sm": state_machine, "expect": text.as_str()})
            }
            ExampleCheck::Timing { row, expect } => {
                json!({"kind": "timing", "row": row, "expect": expect})
            }
        }
    }
}
