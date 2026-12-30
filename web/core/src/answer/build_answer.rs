//! What the build of a program answers.

use crate::contract::ContractText;
use crate::json_object::JsonObject;
use ferisc::Program;
use ferisc::asm::{AsmError, Listing};
use ferisc::config::Pins;
use ferisc::timing::Timing;
use serde_json::{Value, json};
use std::fmt;

/// A built program as the page takes it, or why it did not build.
///
/// It prints as JSON. A program: `{ok: true, words, origin, side_count,
/// wrap_bottom, wrap_top, labels, registers, listing, timing}`, the
/// registers being those for its pins and clock divider. Else `{ok: false,
/// errors: [{line, column, message}]}`.
///
/// # Guarantees
///
/// - `listing` assembles back into the same words and settings.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildAnswer(Value);

impl BuildAnswer {
    /// # Panics
    ///
    /// When a word of `program` is a reserved encoding.
    pub fn from_program(program: &Program, clkdiv: u16, pins: Pins) -> Self {
        let registers = program.registers(clkdiv, pins);
        BuildAnswer(json!({
            "ok": true,
            "words": program.instructions,
            "origin": program.origin,
            "side_count": program.side_count,
            "wrap_bottom": program.wrap_bottom,
            "wrap_top": program.wrap_top,
            "labels": label_values(program),
            "registers": {
                "clkdiv": registers.clkdiv, "execctrl": registers.execctrl,
                "shiftctrl": registers.shiftctrl, "pinctrl": registers.pinctrl,
                "codectrl": registers.codectrl, "crcpoly": registers.crcpoly,
            },
            "listing": Listing::from_program(program).to_string(),
            "timing": timing_value(&Timing::from_program(program)),
        }))
    }
}

impl BuildAnswer {
    /// An answer that the page kept, or had from the build server.
    pub(crate) fn from_value(value: Value) -> Self {
        BuildAnswer(value)
    }

    /// An answer with one error that is on no line.
    pub(crate) fn from_failure(message: &str) -> Self {
        let error = json!({"line": 0, "column": 0, "message": message});
        BuildAnswer(json!({"ok": false, "errors": [error]}))
    }

    /// Assembles the program of a state machine's setup `{program, clkdiv,
    /// pins}`.
    pub(crate) fn from_assembler(setup: JsonObject) -> Self {
        let clkdiv = setup.number("clkdiv") as u16;
        match Listing::from_text(setup.text("program")).assemble() {
            Ok(program) => {
                BuildAnswer::from_program(&program, clkdiv, pins_of(setup.object("pins")))
            }
            Err(error) => BuildAnswer(error_value(&error)),
        }
    }

    pub(crate) fn as_value(&self) -> &Value {
        &self.0
    }

    pub(crate) fn as_object(&self) -> JsonObject<'_> {
        JsonObject::from_value(&self.0)
    }

    pub(crate) fn into_value(self) -> Value {
        self.0
    }

    /// The program, from its listing, which keeps the settings; else from its
    /// words. `None` when it has neither.
    pub(crate) fn to_program(&self) -> Option<Program> {
        let listing = self.0["listing"]
            .as_str()
            .map(|text| Listing::from_text(text).assemble());
        listing
            .and_then(Result::ok)
            .or_else(|| program_of_words(self.as_object()))
    }

    /// System clock cycles a step of the program takes.
    pub(crate) fn step_cycles(&self) -> u32 {
        (self.as_object().object("registers").number("clkdiv") as u32 & 0xFFFF) + 1
    }
}

impl fmt::Display for BuildAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

fn label_values(program: &Program) -> Vec<Value> {
    let mut labels: Vec<(&String, &u8)> = program.labels.iter().collect();
    labels.sort_by_key(|&(name, address)| (address, name));
    labels
        .iter()
        .map(|(name, address)| json!({"name": name, "address": address}))
        .collect()
}

/// `text` is the contract that the program meets exactly.
fn timing_value(timing: &Timing) -> Value {
    json!({
        "intervals": timing.intervals,
        "after_wait": timing.after_wait,
        "data_dependent": timing.data_dependent,
        "computed_jump": timing.computed_jump,
        "text": ContractText::from_timing(timing).as_str(),
    })
}

fn error_value(error: &AsmError) -> Value {
    let error = json!({"line": error.line, "column": 0, "message": error.message});
    json!({"ok": false, "errors": [error]})
}

fn pins_of(setup: JsonObject) -> Pins {
    let pin = |key: &str| setup.number(key) as u8;
    Pins {
        out_base: pin("out_base"),
        set_base: pin("set_base"),
        side_base: pin("side_base"),
        in_base: pin("in_base"),
        jmp_pin: pin("jmp_pin"),
    }
}

fn program_of_words(answer: JsonObject) -> Option<Program> {
    let number = |key: &str| answer.number(key) as u8;
    let words = answer.value("words").as_array()?;
    Some(Program {
        instructions: words
            .iter()
            .map(|word| word.as_u64().unwrap_or(0) as u16)
            .collect(),
        side_count: number("side_count"),
        wrap_bottom: number("wrap_bottom"),
        wrap_top: number("wrap_top"),
        labels: Default::default(),
        origin: number("origin"),
        config: Default::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferisc::programs::uart;

    #[test]
    fn a_program_comes_back_from_its_answer() {
        let program = uart::tx(8);
        let answer = BuildAnswer::from_program(&program, 1, Pins::default());
        let back = answer.to_program().expect("a program");
        assert_eq!(back.instructions, program.instructions);
        assert_eq!(answer.step_cycles(), 2);
    }

    #[test]
    fn a_program_comes_back_from_its_words() {
        let answer = BuildAnswer::from_value(json!({"words": [1, 2], "origin": 3}));
        let program = answer.to_program().expect("a program");
        assert_eq!((program.instructions, program.origin), (vec![1, 2], 3));
    }

    #[test]
    fn a_failure_holds_no_program() {
        assert_eq!(BuildAnswer::from_failure("no server").to_program(), None);
    }

    #[test]
    fn an_assembler_error_names_its_line() {
        let setup = json!({"program": "nop\nbogus"});
        let answer = BuildAnswer::from_assembler(JsonObject::from_value(&setup));
        assert_eq!(answer.as_value()["ok"], false);
        assert_eq!(answer.as_value()["errors"][0]["line"], 2);
    }
}
