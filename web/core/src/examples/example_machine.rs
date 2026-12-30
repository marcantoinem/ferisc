//! A state machine of an example.

use crate::answer::BuildAnswer;
use ferisc::Program;
use ferisc::config::Pins;
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq)]
pub enum ExampleProgram {
    Assembler {
        title: &'static str,
        text: String,
    },
    Rust {
        title: &'static str,
        /// A file of `#[program]` functions, as it is in the repository.
        source: &'static str,
        /// The program of the file to build, with its arguments.
        call: &'static str,
        /// What the macro built from that call: the page uses it while the
        /// example is unchanged and no build server is there.
        built: Program,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExampleMachine {
    pub state_machine: u8,
    pub program: ExampleProgram,
    pub clkdiv: u16,
    pub pins: Pins,
    /// Instructions run through `EXEC` before enabling.
    pub start_up: &'static [&'static str],
}

impl ExampleMachine {
    pub fn to_value(&self) -> Value {
        let (title, language, program, call) = match &self.program {
            ExampleProgram::Assembler { title, text } => (title, "asm", text.as_str(), ""),
            ExampleProgram::Rust {
                title,
                source,
                call,
                ..
            } => (title, "rust", *source, *call),
        };
        json!({
            "sm": self.state_machine, "title": title, "lang": language, "program": program,
            "call": call, "clkdiv": self.clkdiv, "init": self.start_up,
            "built": self.to_built_value(),
            "pins": {
                "out_base": self.pins.out_base, "set_base": self.pins.set_base,
                "side_base": self.pins.side_base, "in_base": self.pins.in_base,
                "jmp_pin": self.pins.jmp_pin,
            },
        })
    }
}

impl ExampleMachine {
    fn to_built_value(&self) -> Option<Value> {
        match &self.program {
            ExampleProgram::Assembler { .. } => None,
            ExampleProgram::Rust { built, .. } => {
                Some(BuildAnswer::from_program(built, self.clkdiv, self.pins).into_value())
            }
        }
    }
}
