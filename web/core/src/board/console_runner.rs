//! The host console.

use super::board::Board;
use super::console_answer::ConsoleAnswer;
use super::console_line::ConsoleLine;
use crate::answer::InstructionText;
use crate::chip::{Breakpoint, ChipDriver};
use crate::host::Register;
use crate::words::{Number, Words};

/// Cycles of a `run` that does not say how many.
const DEFAULT_RUN_CYCLES: u32 = 1000;

/// Runs the host console's commands on a board.
pub struct ConsoleRunner<'a, C: ChipDriver> {
    board: &'a mut Board<C>,
}

impl<'a, C: ChipDriver> ConsoleRunner<'a, C> {
    /// The commands, one a line.
    pub const HELP: [&'static str; 8] = [
        "tx <sm> <words>       push words into a TX FIFO: tx 0 0x41 66 'hi'",
        "rx <sm>               read an RX FIFO until it is empty",
        "exec <sm> <instr>     run one instruction now: exec 0 set pins, 1",
        "read <reg>            read a register: read id · read fstat · read 0x26",
        "write <reg> <value>   write a register: write ctrl 0x0f",
        "run <cycles>          run the clock: run 10000",
        "clear                 clear this console",
        "registers: ctrl fstat irq padout padin id fdebug txfN rxfN clkdivN execctrlN shiftctrlN pinctrlN pcN codectrlN crcpolyN",
    ];

    pub fn new(board: &'a mut Board<C>) -> Self {
        ConsoleRunner { board }
    }

    /// Runs one command line. `breakpoint` stops a `run`.
    pub fn run(&mut self, line: &str, breakpoint: Option<Breakpoint>) -> ConsoleAnswer {
        let mut words = line.split_whitespace();
        let name = words.next().unwrap_or_default().to_ascii_lowercase();
        let arguments: Vec<&str> = words.collect();
        let answer = match name.as_str() {
            "" => Ok(ConsoleAnswer::default()),
            "help" | "?" => Ok(Self::HELP.map(ConsoleLine::note).to_vec().into()),
            "clear" => Ok(ConsoleAnswer {
                clear: true,
                ..ConsoleAnswer::default()
            }),
            "tx" => self.run_push(&arguments),
            "rx" => state_machine_of(&arguments).map(|index| self.read_rx(index).into()),
            "exec" => self.run_execute(&arguments),
            "read" => self.run_read(&arguments),
            "write" => self.run_write(&arguments),
            "run" => Ok(self.run_clock(&arguments, breakpoint)),
            _ => Err(format!("unknown command {name}: try help")),
        };
        answer.unwrap_or_else(|message| vec![ConsoleLine::error(message)].into())
    }

    /// Pushes words into a TX FIFO until it is full.
    pub fn push_tx(&mut self, state_machine: u8, words: &Words) -> Vec<ConsoleLine> {
        if words.as_slice().is_empty() {
            return vec![ConsoleLine::error(
                "nothing to push: write words like 0x41, 66, 'hi'",
            )];
        }
        let count = self
            .board
            .host_mut()
            .push_all(state_machine, words.as_slice());
        let (pushed, left) = words.as_slice().split_at(count);
        let pushed: Vec<String> = pushed
            .iter()
            .map(|&word| Number::from_value(word).to_hex_word())
            .collect();
        let done = (count > 0)
            .then(|| ConsoleLine::plain(format!("TX{state_machine} ← {}", pushed.join(" "))));
        let refused = (!left.is_empty()).then(|| {
            let count = left.len();
            ConsoleLine::error(format!(
                "TX FIFO {state_machine} full: {count} word(s) not pushed"
            ))
        });
        done.into_iter().chain(refused).collect()
    }

    /// Reads an RX FIFO until it is empty.
    pub fn read_rx(&mut self, state_machine: u8) -> Vec<ConsoleLine> {
        let words = self.board.host_mut().drain(state_machine);
        if words.is_empty() {
            return vec![ConsoleLine::note(format!("RX{state_machine}: empty"))];
        }
        let to_line = |&word: &u32| ConsoleLine::plain(received_text(state_machine, word));
        words.iter().map(to_line).collect()
    }
}

impl<C: ChipDriver> ConsoleRunner<'_, C> {
    fn run_push(&mut self, arguments: &[&str]) -> Result<ConsoleAnswer, String> {
        let state_machine = state_machine_of(arguments)?;
        Ok(self
            .push_tx(state_machine, &Words::from_text(&second_on(arguments)))
            .into())
    }

    fn run_execute(&mut self, arguments: &[&str]) -> Result<ConsoleAnswer, String> {
        let state_machine = state_machine_of(arguments)?;
        let text = second_on(arguments);
        let build = self.board.build(state_machine);
        let side_count = build.map_or(0, |build| build.as_object().number("side_count") as u32);
        let word = InstructionText::from_text(&text).to_word(side_count)?;
        self.board.host_mut().execute(state_machine, word);
        let shown = Number::from_value(word).to_hex_half_word();
        Ok(vec![ConsoleLine::plain(format!(
            "EXEC SM{state_machine} {shown}  {text}"
        ))]
        .into())
    }

    fn run_read(&mut self, arguments: &[&str]) -> Result<ConsoleAnswer, String> {
        let register = register_of(&arguments.join(" ")).ok_or("which register? e.g. read id")?;
        let value = self.board.host_mut().read(register);
        let shown = Number::from_value(value).to_hex_word();
        let line = format!("{} → {shown}  ({value})", address_text(register));
        Ok(vec![ConsoleLine::plain(line)].into())
    }

    fn run_write(&mut self, arguments: &[&str]) -> Result<ConsoleAnswer, String> {
        let register = arguments.first().and_then(|name| register_of(name));
        let value = Words::from_text(&second_on(arguments))
            .as_slice()
            .first()
            .copied();
        let (register, value) = register.zip(value).ok_or("write <register> <value>")?;
        self.board.host_mut().write(register, value);
        let shown = Number::from_value(value).to_hex_word();
        Ok(vec![ConsoleLine::plain(format!(
            "{} ← {shown}",
            address_text(register)
        ))]
        .into())
    }

    fn run_clock(&mut self, arguments: &[&str], breakpoint: Option<Breakpoint>) -> ConsoleAnswer {
        let words = Words::from_text(&arguments.join(" "));
        let cycles = words
            .as_slice()
            .first()
            .map_or(DEFAULT_RUN_CYCLES, |&cycles| cycles.max(1));
        let is_whole = self.board.chip_mut().run(cycles, breakpoint) == cycles;
        ConsoleAnswer {
            stopped: breakpoint.filter(|_| !is_whole),
            ..ConsoleAnswer::default()
        }
    }
}

fn state_machine_of(arguments: &[&str]) -> Result<u8, String> {
    let number = arguments.first().and_then(|number| number.parse().ok());
    number
        .filter(|&number| number < 4)
        .ok_or_else(|| "which state machine? 0 to 3".to_string())
}

/// The command line from its second argument on.
fn second_on(arguments: &[&str]) -> String {
    arguments.get(1..).unwrap_or_default().join(" ")
}

/// A register by its name (`fstat`, `clkdiv2`) or its address.
fn register_of(text: &str) -> Option<Register> {
    let address = || Number::from_text(text).map(|number| Register::from_address(number.to_u32()));
    Register::from_name(&text.trim().to_ascii_lowercase()).or_else(address)
}

fn address_text(register: Register) -> String {
    Number::from_value(u32::from(register.to_address())).to_hex_byte()
}

fn received_text(state_machine: u8, word: u32) -> String {
    let byte_text =
        |byte: u32| format!("{byte} {}", Number::from_value(byte).to_quoted_character());
    format!(
        "RX{state_machine} → {}   low byte {}   top byte {}",
        Number::from_value(word).to_hex_word(),
        byte_text(word & 0xFF),
        byte_text(word >> 24)
    )
    .trim_end()
    .to_string()
}
