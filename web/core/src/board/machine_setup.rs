//! The setup of one state machine.

use crate::answer::{BuildAnswer, InstructionText};
use crate::json_object::JsonObject;
use serde_json::{Value, json};

/// A state machine ready to load.
#[derive(Clone, Debug, PartialEq)]
pub struct MachineSetup {
    pub state_machine: u8,
    pub build: BuildAnswer,
    /// Instructions to run through `EXEC` before it is enabled.
    pub start_up: Vec<u32>,
}

impl MachineSetup {
    /// Why a Rust program does not build in the page: it takes cargo.
    pub const NO_SERVER: &'static str = "Rust builds with cargo on the build server (web/server), which this page cannot reach. \
         Open the page from the server, or switch this state machine to assembly.";

    /// Reads `{sm, lang, program, clkdiv, pins, init, built?}` and builds the
    /// program; `built` is one that the build server made.
    ///
    /// # Errors
    ///
    /// When the program or a start-up instruction does not build: every
    /// error, `{sm, line, column, message}`.
    pub fn from_json(setup: JsonObject) -> Result<Self, Vec<Value>> {
        let build = build_of(setup);
        if build.as_value()["ok"] != true {
            let errors = build.as_object().items("errors");
            return Err(errors
                .map(|error| with_state_machine(error, setup))
                .collect());
        }
        let side_count = build.as_object().number("side_count") as u32;
        let (words, errors): (Vec<_>, Vec<_>) = setup
            .items("init")
            .map(|text| start_up_word(text.as_str().unwrap_or_default(), side_count))
            .partition(Result::is_ok);
        if !errors.is_empty() {
            let to_value = |message| start_up_error(message, setup);
            return Err(errors
                .into_iter()
                .filter_map(Result::err)
                .map(to_value)
                .collect());
        }
        Ok(MachineSetup {
            state_machine: setup.number("sm") as u8,
            build,
            start_up: words.into_iter().flatten().collect(),
        })
    }
}

fn build_of(setup: JsonObject) -> BuildAnswer {
    match (setup.value("built"), setup.text("lang")) {
        (Value::Null, "rust") => BuildAnswer::from_failure(MachineSetup::NO_SERVER),
        (Value::Null, _) => BuildAnswer::from_assembler(setup),
        (built, _) => BuildAnswer::from_value(built.clone()),
    }
}

fn with_state_machine(error: &Value, setup: JsonObject) -> Value {
    let mut error = error.clone();
    error["sm"] = json!(setup.number("sm"));
    error
}

fn start_up_word(text: &str, side_count: u32) -> Result<u32, String> {
    let word = InstructionText::from_text(text).to_word(side_count);
    word.map_err(|message| format!("start-up `{text}`: {message}"))
}

fn start_up_error(message: String, setup: JsonObject) -> Value {
    json!({"sm": setup.number("sm"), "line": 0, "column": 0, "message": message})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(setup: Value) -> Result<MachineSetup, Vec<Value>> {
        MachineSetup::from_json(JsonObject::from_value(&setup))
    }

    #[test]
    fn an_assembler_program_is_built_with_its_start_up() {
        let setup = json!({"sm": 2, "program": "nop", "init": ["set pins, 1"]});
        let machine = read(setup).expect("it builds");
        assert_eq!(machine.state_machine, 2);
        assert_eq!(machine.start_up.len(), 1);
    }

    #[test]
    fn a_program_that_does_not_build_names_its_state_machine() {
        let errors = read(json!({"sm": 1, "program": "bogus"})).expect_err("no instruction");
        assert_eq!(
            (&errors[0]["sm"], &errors[0]["line"]),
            (&json!(1), &json!(1))
        );
    }

    #[test]
    fn a_rust_program_needs_the_build_server() {
        let errors = read(json!({"lang": "rust", "program": ""})).expect_err("no server");
        assert_eq!(errors[0]["message"], MachineSetup::NO_SERVER);
    }

    #[test]
    fn every_start_up_error_is_given() {
        let setup = json!({"program": "nop", "init": ["bogus", "nop", ""]});
        assert_eq!(read(setup).expect_err("two do not read").len(), 2);
    }
}
