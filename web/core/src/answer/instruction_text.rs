//! One instruction as text.

use ferisc::asm::Listing;
use ferisc::isa::Instr;

/// An instruction as the assembler takes it and listings print it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstructionText(String);

impl InstructionText {
    pub fn from_text(text: &str) -> Self {
        InstructionText(text.to_string())
    }

    /// A reserved word reads as a comment that says so.
    pub fn from_word(word: u16, side_count: u8) -> Self {
        let instruction = Instr::from_word(word, side_count).map(|instr| instr.to_string());
        InstructionText(instruction.unwrap_or_else(|| format!("; reserved {word:#06x}")))
    }

    pub fn into_text(self) -> String {
        self.0
    }

    /// The word for a program with `side_count` side-set bits.
    ///
    /// # Errors
    ///
    /// When the text does not assemble, or is not exactly one instruction.
    pub fn to_word(&self, side_count: u32) -> Result<u32, String> {
        let text = format!(".side_set {side_count}\n{}", self.0);
        let program = Listing::from_text(text)
            .assemble()
            .map_err(|error| error.message)?;
        match program.instructions[..] {
            [word] => Ok(u32::from(word)),
            _ => Err("expected exactly one instruction".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_instruction_reads_back() {
        let word = InstructionText::from_text("set pins, 1")
            .to_word(0)
            .expect("it assembles");
        assert_eq!(
            InstructionText::from_word(word as u16, 0).into_text(),
            "set pins, 1"
        );
    }

    #[test]
    fn a_reserved_word_says_so() {
        let reserved = (0..=u16::MAX).find(|&word| Instr::from_word(word, 0).is_none());
        let word = reserved.expect("a reserved word");
        let text = InstructionText::from_word(word, 0).into_text();
        assert_eq!(text, format!("; reserved {word:#06x}"));
    }

    #[test]
    fn two_instructions_are_refused() {
        let two = InstructionText::from_text("set x, 3\nset y, 1");
        assert_eq!(
            two.to_word(0),
            Err("expected exactly one instruction".to_string())
        );
    }

    #[test]
    fn the_assembler_says_what_is_wrong() {
        assert!(InstructionText::from_text("bogus").to_word(0).is_err());
    }
}
