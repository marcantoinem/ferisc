//! The requests of the page.

use crate::answer::{BuildAnswer, InstructionText};
use crate::bench::BenchRunner;
use crate::board::{Board, ConsoleRunner, MachineSetup};
use crate::catalog::Catalog;
use crate::chip::ChipDriver;
use crate::contract::ProgramDelayer;
use crate::decoder::ProtocolDecoder;
use crate::device::DevicePlayer;
use crate::examples::ExampleList;
use crate::json_object::JsonObject;
use crate::trace::{CycleSpan, TraceLevelReader};
use crate::words::Words;
use serde_json::{Value, json};

/// Routes each request to the part of the simulator that answers it.
pub struct RequestRouter<C: ChipDriver> {
    board: Board<C>,
}

impl<C: ChipDriver> RequestRouter<C> {
    pub fn new(chip: C) -> Self {
        RequestRouter {
            board: Board::new(chip),
        }
    }

    /// The answer to a request in JSON; see
    /// [`Simulator::answer`](crate::Simulator::answer). What is not JSON is
    /// an unknown operation.
    pub fn route(&mut self, request: &[u8]) -> String {
        let request: Value = serde_json::from_slice(request).unwrap_or_default();
        self.route_object(JsonObject::from_value(&request))
            .to_string()
    }
}

impl<C: ChipDriver> RequestRouter<C> {
    fn route_object(&mut self, request: JsonObject) -> Value {
        match request.text("op") {
            "examples" => ExampleList::new().to_value(),
            "catalog" => catalog_answer::<C>(),
            "assemble" => BuildAnswer::from_assembler(request.object("sm")).into_value(),
            "disassemble" => disassemble(request),
            "run" => BenchRunner::new(&mut self.board).run(request.object("config")),
            "console" => self.run_command(request),
            "tx" => self.push_tx(request),
            "rx" => {
                json!(ConsoleRunner::new(&mut self.board).read_rx(request.state_machine()))
            }
            "decode" => self.decode(request),
            "play" => {
                json!(DevicePlayer::new(self.board.chip_mut()).play(request.value("device")))
            }
            "late" => delay(request),
            other => json!({"error": format!("unknown op {other}")}),
        }
    }

    fn run_command(&mut self, request: JsonObject) -> Value {
        let mut console = ConsoleRunner::new(&mut self.board);
        json!(console.run(request.text("text"), request.breakpoint()))
    }

    fn push_tx(&mut self, request: JsonObject) -> Value {
        let words = Words::from_text(request.text("text"));
        json!(ConsoleRunner::new(&mut self.board).push_tx(request.state_machine(), &words))
    }

    fn decode(&self, request: JsonObject) -> Value {
        let span = CycleSpan::new(request.number("begin"), request.number("end"));
        let levels = TraceLevelReader::new(self.board.chip(), span);
        json!(ProtocolDecoder::new(request.value("setup")).decode(&levels, span))
    }
}

fn catalog_answer<C: ChipDriver>() -> Value {
    json!({
        "decoders": Catalog::of_decoders().to_value(),
        "devices": Catalog::of_devices().to_value(),
        "help": ConsoleRunner::<C>::HELP,
        "no_server": MachineSetup::NO_SERVER,
    })
}

fn disassemble(request: JsonObject) -> Value {
    let (word, side_count) = (request.number("word") as u16, request.number("side") as u8);
    json!(InstructionText::from_word(word, side_count).into_text())
}

fn delay(request: JsonObject) -> Value {
    let program = BuildAnswer::from_value(request.value("built").clone()).to_program();
    let program = program.ok_or_else(|| "no program".to_string());
    match program.and_then(|program| ProgramDelayer::new(program).delay()) {
        Ok(delayed) => json!({"listing": delayed.listing, "address": delayed.address}),
        Err(error) => json!({"error": error}),
    }
}
