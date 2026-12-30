//! One run of a setup.

use super::check_runner::CheckRunner;
use crate::board::{Board, BoardLoader};
use crate::chip::ChipDriver;
use crate::device::{DevicePlayer, Responder, ResponderRunner, ResponderSelector, ResponderState};
use crate::json_object::JsonObject;
use crate::trace::CycleSpan;
use crate::words::Words;
use serde_json::{Value, json};

/// Cycles of a run when the setup does not say.
const DEFAULT_RUN_CYCLES: u64 = 1000;

/// Runs a setup on a board and checks what it gives.
pub struct BenchRunner<'a, C: ChipDriver> {
    board: &'a mut Board<C>,
}

impl<'a, C: ChipDriver> BenchRunner<'a, C> {
    pub fn new(board: &'a mut Board<C>) -> Self {
        BenchRunner { board }
    }

    /// `{errors}` when a program does not build; else `{errors: [], programs,
    /// start, end, cycles, stopped, device, checks: [{ok, title, expected,
    /// got, accept, note}]}`: the programs start at cycle `start` and the run
    /// ends at `end`. A run that stops on the breakpoint checks nothing, so
    /// the chip stays as it stopped.
    pub fn run(&mut self, config: JsonObject) -> Value {
        if let Err(errors) = BoardLoader::new(self.board).load(config) {
            return json!({"errors": errors});
        }
        let begin_cycle = self.board.chip().state().trace_written_cycles;
        let mut responder = ResponderSelector::new(config.value("device")).select();
        let wanted = config.number_or("run", DEFAULT_RUN_CYCLES) as u32;
        let cycles = match responder.as_deref_mut() {
            Some(responder) => self.run_with(responder, wanted, config),
            None => self.run_alone(wanted, config),
        };
        let run = CycleSpan::new(begin_cycle, self.board.chip().state().trace_written_cycles);
        let device = responder.as_deref().map(Responder::state);
        let is_whole = cycles >= wanted;
        let checks = is_whole.then(|| self.check_all(config, run, device.map(memory_words)));
        json!({
            "errors": [], "programs": self.board.to_programs_value(),
            "start": run.begin_cycle, "end": run.end_cycle, "cycles": cycles, "stopped": !is_whole,
            "checks": checks.unwrap_or_default(), "device": device.map(device_value),
        })
    }
}

impl<C: ChipDriver> BenchRunner<'_, C> {
    fn run_with(&mut self, responder: &mut dyn Responder, cycles: u32, config: JsonObject) -> u32 {
        ResponderRunner::new(self.board.chip_mut(), responder).run(cycles, config.breakpoint())
    }

    fn run_alone(&mut self, cycles: u32, config: JsonObject) -> u32 {
        if *config.value("device_auto") == true && config.value("device").is_object() {
            DevicePlayer::new(self.board.chip_mut()).play(config.value("device"));
        }
        self.board.chip_mut().run(cycles, config.breakpoint())
    }

    fn check_all(
        &mut self,
        config: JsonObject,
        run: CycleSpan,
        memory: Option<Words>,
    ) -> Vec<Value> {
        let mut checker = CheckRunner::new(self.board, config, run, memory);
        config
            .objects("checks")
            .map(|check| checker.run(check))
            .collect()
    }
}

fn memory_words(device: &ResponderState) -> Words {
    Words::from_values(device.memory.iter().map(|&byte| u32::from(byte)).collect())
}

fn device_value(device: &ResponderState) -> Value {
    json!({"log": device.log, "memory": memory_words(device).to_label()})
}
