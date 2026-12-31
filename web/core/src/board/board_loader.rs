use super::board::Board;
use super::machine_setup::MachineSetup;
use crate::chip::{ChipDriver, PadMode, PadSetup};
use crate::host::Register;
use crate::json_object::JsonObject;
use crate::words::Words;
use serde_json::Value;

const GPIO_COUNT: u32 = 16;

const STATE_MACHINE_COUNT: u8 = 4;

/// Cycles the trace keeps when the setup does not say.
const DEFAULT_TRACE_CYCLES: u64 = 1 << 20;

/// Half a period of a square wave when the setup does not say.
const DEFAULT_HALF_CYCLES: u64 = 1;

/// Loads a setup in a board as the tests do: reset, pads, load, configure,
/// start-up instructions, TX words, enable.
pub struct BoardLoader<'a, C: ChipDriver> {
    board: &'a mut Board<C>,
}

impl<'a, C: ChipDriver> BoardLoader<'a, C> {
    pub fn new(board: &'a mut Board<C>) -> Self {
        BoardLoader { board }
    }

    /// `config`: `{sms: [{sm, lang, program, clkdiv, pins, init, built?}],
    /// pads: [{gpio, mode, source, half, phase}], tx: [{sm, words | text}],
    /// enable, trace}`. A state machine whose `built` is no program, with no
    /// error to say why, stays empty.
    ///
    /// # Errors
    ///
    /// When a program or a start-up instruction does not build: every error,
    /// with its state machine. The board is then as it was.
    pub fn load(&mut self, config: JsonObject) -> Result<(), Vec<Value>> {
        let (ready, refused): (Vec<_>, Vec<_>) = config
            .objects("sms")
            .map(MachineSetup::from_json)
            .partition(Result::is_ok);
        let errors: Vec<Value> = refused
            .into_iter()
            .filter_map(Result::err)
            .flatten()
            .collect();
        if !errors.is_empty() {
            return Err(errors);
        }
        let machines: Vec<MachineSetup> = ready.into_iter().flatten().collect();
        let loaded = machines
            .iter()
            .fold(0, |mask, machine| mask | 1 << machine.state_machine);

        self.board
            .chip_mut()
            .reset(config.number_or("trace", DEFAULT_TRACE_CYCLES) as u32);
        self.set_pads(config);
        (0..STATE_MACHINE_COUNT).for_each(|index| self.board.set_build(index, None));
        machines
            .into_iter()
            .for_each(|machine| self.load_machine(machine));
        config
            .objects("tx")
            .for_each(|queue| self.queue_words(queue));
        self.board
            .host_mut()
            .control(config.number_or("enable", loaded) as u8);
        Ok(())
    }
}

impl<C: ChipDriver> BoardLoader<'_, C> {
    /// A pad that the setup does not name is pulled up.
    fn set_pads(&mut self, config: JsonObject) {
        let pulled_up = (0..GPIO_COUNT).map(PadSetup::pulled_up);
        let named = config.objects("pads").map(pad_setup);
        pulled_up
            .chain(named)
            .for_each(|setup| self.board.chip_mut().drive_pad(setup));
    }

    fn load_machine(&mut self, machine: MachineSetup) {
        let state_machine = machine.state_machine;
        let program = machine.build.as_object();
        let words: Vec<u32> = program.numbers("words").collect();
        let mut host = self.board.host_mut();
        host.load(
            1 << state_machine,
            &words,
            program.number("origin") as u32 as usize,
        );
        let registers = program.object("registers");
        for (name, register) in [
            ("clkdiv", Register::clkdiv(state_machine)),
            ("execctrl", Register::execctrl(state_machine)),
            ("shiftctrl", Register::shiftctrl(state_machine)),
            ("pinctrl", Register::pinctrl(state_machine)),
            ("codectrl", Register::codectrl(state_machine)),
            ("crcpoly", Register::crcpoly(state_machine)),
        ] {
            host.write(register, registers.number(name) as u32);
        }
        machine
            .start_up
            .iter()
            .for_each(|&word| host.execute(state_machine, word));
        self.board.set_build(state_machine, Some(machine.build));
    }

    /// Queues words given as numbers, or as text (`0x41 66 'hi'`).
    fn queue_words(&mut self, queue: JsonObject) {
        let register = Register::txf(queue.number("sm") as u8);
        let words = match queue.value("text") {
            Value::String(text) => Words::from_text(text),
            _ => Words::from_values(queue.numbers("words").collect()),
        };
        words
            .as_slice()
            .iter()
            .for_each(|&word| self.board.host_mut().write(register, word));
    }
}

fn pad_setup(pad: JsonObject) -> PadSetup {
    PadSetup {
        gpio: pad.number("gpio") as u32,
        mode: PadMode::from_name(pad.text("mode")).unwrap_or(PadMode::High),
        source: pad.number("source") as u32,
        half_cycles: pad.number_or("half", DEFAULT_HALF_CYCLES) as u32,
        phase_cycles: pad.number("phase") as u32,
    }
}
