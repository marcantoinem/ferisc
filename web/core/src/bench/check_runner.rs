//! The checks of a run.

use super::value_reading::ValueReading;
use super::wave_checker::WaveChecker;
use crate::board::Board;
use crate::catalog::Catalog;
use crate::chip::ChipDriver;
use crate::contract::{ContractChecker, ContractText};
use crate::decoder::{FrameKind, ProtocolDecoder};
use crate::json_object::JsonObject;
use crate::rules::RuleChecker;
use crate::trace::{CycleSpan, Row, TraceLevelReader, Waveform};
use crate::words::Words;
use serde_json::{Value, json};

/// Runs the checks of a setup, one after the other, on the board that ran
/// it.
pub struct CheckRunner<'a, C: ChipDriver> {
    board: &'a mut Board<C>,
    config: JsonObject<'a>,
    run: CycleSpan,
    /// The memory of the board device, if it has one.
    memory: Option<Words>,
}

impl<'a, C: ChipDriver> CheckRunner<'a, C> {
    pub fn new(
        board: &'a mut Board<C>,
        config: JsonObject<'a>,
        run: CycleSpan,
        memory: Option<Words>,
    ) -> Self {
        CheckRunner {
            board,
            config,
            run,
            memory,
        }
    }

    pub fn run(&mut self, check: JsonObject) -> Value {
        match check.text("kind") {
            "wave" => self.run_wave(check),
            "contract" => self.run_contract(check),
            "timing" => self.run_timing(check),
            "frames" => self.run_values(check, Self::read_frames),
            "rx" => self.run_values(check, Self::read_rx),
            "memory" => self.run_values(check, Self::read_memory),
            other => json!({
                "ok": false, "title": other, "expected": "", "got": "", "note": "unknown check",
            }),
        }
    }
}

impl<C: ChipDriver> CheckRunner<'_, C> {
    fn run_wave(&self, check: JsonObject) -> Value {
        let row = Row::from_id(check.value("row").as_i64().unwrap_or(0));
        let levels = TraceLevelReader::new(self.board.chip(), self.run);
        let reference = Waveform::from_words(Words::from_text(check.text("expect")).as_slice());
        WaveChecker::new(&levels, row, self.run).check(&reference)
    }

    fn run_contract(&self, check: JsonObject) -> Value {
        let state_machine = check.state_machine();
        let checker = ContractChecker::new(self.board.build(state_machine));
        let mut answer = checker.check(&ContractText::from_text(check.text("expect")));
        answer["title"] = format!("SM{state_machine} timing contract").into();
        answer["expected"] = check.text("expect").trim().into();
        answer
    }

    fn run_timing(&self, check: JsonObject) -> Value {
        // The cycle before the run tells an edge at its start.
        let begin_cycle = self.run.begin_cycle.saturating_sub(1);
        let span = CycleSpan::new(begin_cycle, self.run.end_cycle);
        let levels = TraceLevelReader::new(self.board.chip(), span);
        let row = check.value("row").as_i64().map(Row::from_id);
        let mut answer = RuleChecker::new(&levels, row, self.run).check(check.text("expect"));
        answer["title"] = "timing".into();
        answer["expected"] = check.text("expect").trim().into();
        answer
    }

    fn run_values(
        &mut self,
        check: JsonObject,
        read: fn(&mut Self, JsonObject) -> Result<ValueReading, Unreadable>,
    ) -> Value {
        let expected = Words::from_text(check.text("expect"));
        match read(self, check) {
            Ok(reading) => reading.to_check(&expected),
            Err(Unreadable { title, note }) => json!({
                "ok": false, "title": title, "expected": expected.to_label(), "got": "",
                "note": note,
            }),
        }
    }

    /// Over all that the trace holds.
    fn read_frames(&mut self, check: JsonObject) -> Result<ValueReading, Unreadable> {
        let index = check.number("decoder") as usize;
        let decoder = self.config.value("decoders").get(index);
        let setup = decoder.ok_or(Unreadable {
            title: "decoder",
            note: "this decoder was removed",
        })?;
        let state = self.board.chip().state();
        let end_cycle = state.trace_written_cycles;
        let begin_cycle = end_cycle.saturating_sub(u64::from(state.trace_capacity_cycles));
        let span = CycleSpan::new(begin_cycle, end_cycle);
        let levels = TraceLevelReader::new(self.board.chip(), span);
        let frames = ProtocolDecoder::new(setup).decode(&levels, span);
        let name = Catalog::of_decoders().name_of(setup).unwrap_or("?");
        let values = frames.iter().filter_map(|frame| frame.value).collect();
        let error_count = frames
            .iter()
            .filter(|frame| frame.kind == FrameKind::Error)
            .count();
        Ok(ValueReading {
            remark: errors_text(error_count),
            ..ValueReading::new(format!("{name} frames"), values)
        })
    }

    fn read_rx(&mut self, check: JsonObject) -> Result<ValueReading, Unreadable> {
        let state_machine = check.state_machine();
        let words = self.board.host_mut().drain(state_machine);
        let (part, values) = match check.value("field").as_str() {
            Some("top") => (" top bytes", words.iter().map(|word| word >> 24).collect()),
            Some("low") => (" low bytes", words.iter().map(|word| word & 0xFF).collect()),
            _ => ("", words),
        };
        Ok(ValueReading::new(
            format!("RX FIFO {state_machine}{part}"),
            values,
        ))
    }

    fn read_memory(&mut self, _check: JsonObject) -> Result<ValueReading, Unreadable> {
        const TITLE: &str = "device memory";
        let missing = Unreadable {
            title: TITLE,
            note: "the board device has no memory",
        };
        let memory = self.memory.as_ref().ok_or(missing)?;
        Ok(ValueReading::new(
            TITLE.to_string(),
            memory.as_slice().to_vec(),
        ))
    }
}

/// Why a check has no value to read.
struct Unreadable {
    title: &'static str,
    note: &'static str,
}

fn errors_text(error_count: usize) -> String {
    match error_count {
        0 => String::new(),
        1 => "1 frame with an error".to_string(),
        _ => format!("{error_count} frames with an error"),
    }
}
