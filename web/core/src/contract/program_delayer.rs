//! "Make it late".

use ferisc::Program;
use ferisc::asm::Listing;
use ferisc::isa::Instr;

/// A program made one step late.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DelayedProgram {
    pub listing: String,
    /// The instruction that has one more delay step.
    pub address: usize,
}

/// Delays a program one step where a pin moves.
pub struct ProgramDelayer {
    program: Program,
}

impl ProgramDelayer {
    pub fn new(program: Program) -> Self {
        ProgramDelayer { program }
    }

    /// One more delay on the first instruction of the main loop that writes
    /// pins (or changes the side-set value) and has room for it; on one
    /// before the loop when the loop has none.
    ///
    /// # Errors
    ///
    /// When no such instruction has room for one more step.
    pub fn delay(mut self) -> Result<DelayedProgram, String> {
        let count = self.program.instructions.len();
        let loop_start = self.program.wrap_bottom.saturating_sub(self.program.origin);
        let mut order = (usize::from(loop_start)..count).chain(0..usize::from(loop_start));
        let delayed = order.find_map(|index| Some((index, self.delayed_word(index)?)));
        let (index, word) =
            delayed.ok_or("no instruction that moves a pin has room for one more delay step")?;
        self.program.instructions[index] = word;
        Ok(DelayedProgram {
            listing: Listing::from_program(&self.program).to_string(),
            address: usize::from(self.program.origin) + index,
        })
    }
}

impl ProgramDelayer {
    fn delayed_word(&self, index: usize) -> Option<u16> {
        let side_count = self.program.side_count;
        let mut instruction = Instr::from_word(self.program.instructions[index], side_count)?;
        if !instruction.op.writes_pins() && instruction.side.is_none() {
            return None;
        }
        instruction.delay_steps += 1;
        instruction.to_word(side_count).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn delay(text: &str) -> Result<DelayedProgram, String> {
        ProgramDelayer::new(Listing::from_text(text).assemble().expect("it assembles")).delay()
    }

    #[test]
    fn the_main_loop_comes_first() {
        let delayed = delay("set pins, 1\n.wrap_target\nnop\nset pins, 0 [2]\n.wrap");
        assert_eq!(delayed.map(|program| program.address), Ok(2));
    }

    #[test]
    fn a_program_that_moves_no_pin_cannot_be_late() {
        assert!(delay("nop\nnop").is_err());
    }
}
