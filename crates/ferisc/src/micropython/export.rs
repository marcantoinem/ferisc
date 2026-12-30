//! One program of a Python file.

use crate::Program;
use crate::config::Pins;
use std::fmt;

/// Words on a line of Python.
const LINE_WORDS: usize = 8;

/// A program and its name in Python.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export {
    /// A Python identifier.
    pub name: &'static str,
    /// Written above the program, one Python comment a line.
    pub comment: &'static str,
    pub program: Program,
}

impl Export {
    pub fn new(name: &'static str, comment: &'static str, program: Program) -> Self {
        Export {
            name,
            comment,
            program,
        }
    }
}

/// The Python definition: a `ferisc.Program` with its words, and its registers
/// with every pin group at GPIO 0. `Ferisc.setup` adds the pins and the clock
/// divider.
impl fmt::Display for Export {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for line in self.comment.lines() {
            writeln!(f, "# {line}")?;
        }
        writeln!(f, "{} = Program(\n    (", self.name)?;
        for words in self.program.instructions.chunks(LINE_WORDS) {
            let words: Vec<String> = words.iter().map(|w| format!("0x{w:04X},")).collect();
            writeln!(f, "        {}", words.join(" "))?;
        }
        let registers = self.program.registers(0, Pins::default());
        writeln!(f, "    ),\n    origin={},", self.program.origin)?;
        writeln!(f, "    execctrl=0x{:X},", registers.execctrl)?;
        writeln!(f, "    shiftctrl=0x{:X},", registers.shiftctrl)?;
        writeln!(f, "    pinctrl=0x{:X},", registers.pinctrl)?;
        writeln!(f, "    codectrl=0x{:X},", registers.codectrl)?;
        writeln!(f, "    crcpoly=0x{:X},\n)", registers.crcpoly)
    }
}
