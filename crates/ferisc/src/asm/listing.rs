//! The text of a program.

use super::AsmError;
use super::assembler::Assembler;
use super::setting_writer::SettingWriter;
use crate::Program;
use std::fmt;

/// A program as assembler text.
///
/// # Guarantees
///
/// The listing of a program assembles to the same instructions, settings and
/// wrap addresses, at address 0.
///
/// # Examples
///
/// ```
/// use ferisc::asm::Listing;
/// use ferisc::programs::uart;
///
/// let text = Listing::from_program(&uart::tx(8)).to_string();
/// let program = Listing::from_text(text).assemble().unwrap();
/// assert_eq!(program.instructions, uart::tx(8).instructions);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing(String);

impl Listing {
    /// `text` is checked by [`assemble`](Self::assemble).
    pub fn from_text(text: impl Into<String>) -> Self {
        Listing(text.into())
    }

    /// With the directives of the program's settings.
    pub fn from_program(program: &Program) -> Self {
        Listing(SettingWriter::new().write(&program.config) + &program.to_string())
    }

    /// The program that the text describes. A label may be used before it is
    /// defined.
    ///
    /// # Errors
    ///
    /// [`AsmError`], for the first line that is not in the syntax of
    /// [`asm`](super) or does not fit an instruction, and for a program
    /// longer than instruction memory.
    pub fn assemble(&self) -> Result<Program, AsmError> {
        Assembler::new().assemble(&self.0)
    }
}

impl fmt::Display for Listing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
// Instruction words are grouped by field: opcode, delay/side-set, operands.
#[allow(clippy::unusual_byte_groupings)]
mod tests {
    use super::*;

    fn assemble(text: &str) -> Result<Program, AsmError> {
        Listing::from_text(text).assemble()
    }

    fn one(text: &str) -> u16 {
        assemble(text).unwrap().instructions[0]
    }

    #[test]
    fn encodings() {
        assert_eq!(one("jmp 3"), 0x0003);
        assert_eq!(one("jmp x-- 5"), 0b000_00000_010_00101);
        assert_eq!(one("wait 1 pin 2"), 0b001_00000_1_01_00010);
        assert_eq!(one("wait 1 time 0"), 0b001_00000_1_11_00000);
        assert_eq!(one("mov y, time"), 0b101_00000_010_11_011);
        assert_eq!(one("in pins, 8"), 0b010_00000_000_01000);
        assert_eq!(one("out x, 32"), 0b011_00000_001_00000);
        assert_eq!(one("pull"), 0b100_00000_1010_0000);
        assert_eq!(one("push iffull noblock"), 0b100_00000_0100_0000);
        assert_eq!(one("mov x, ~osr"), 0b101_00000_001_01_111);
        assert_eq!(one("mov crc, ~null"), 0b101_00000_011_01_011);
        assert_eq!(one("mov osr, crc"), 0b101_00000_111_00_100);
        assert_eq!(one("irq clear 3"), 0b110_00000_0100_0011);
        assert_eq!(one("set pindirs, 1 [7]"), 0b111_00111_100_00001);
        assert_eq!(one(".side_set 2\nnop side 3 [1]"), 0b101_11001_010_00_010);
    }

    #[test]
    fn labels_and_wrap() {
        let p = assemble("start: nop\n.wrap_target\nloop:\n  jmp loop\n.wrap\njmp start").unwrap();
        assert_eq!(p.instructions, vec![0xA042, 0x0001, 0x0000]);
        assert_eq!((p.wrap_bottom, p.wrap_top), (1, 1));
    }

    #[test]
    fn jumps_stay_in_their_page() {
        let mut src = String::from("start: jmp far\n");
        for _ in 1..40 {
            src.push_str("nop\n");
        }
        src.push_str("far: jmp x-- far\nback: jmp start\n");
        // `jmp far` at 0 targets 40: another page.
        assert!(assemble(&src).is_err());
        let src = src
            .replacen("start: jmp far", "start: nop", 1)
            .replace("back: jmp start", "back: jmp far");
        let p = assemble(&src).unwrap();
        assert_eq!(p.label("far"), 40);
        assert_eq!(p.instructions[40], 0b000_00000_010_01000, "page offset 8");
        assert_eq!(p.instructions[41], 0b000_00000_000_01000);
        assert!(assemble(&"nop\n".repeat(257)).is_err());
    }

    #[test]
    fn settings_directives() {
        let p = assemble(
            ".out_count 2\n.set_count 1\n.jmp_irq 3\n.wait_timeout\n\
             .shift autopull out_right=false pull_threshold=8 tx_link=1\n\
             .coder tx rx nrzi stuff_len=6 bit_steps=4 crc_poly=0x8005\nnop",
        )
        .unwrap();
        let c = p.config;
        assert_eq!(
            (c.out_count, c.set_count, c.jmp_irq, c.wait_timeout),
            (2, 1, Some(3), true)
        );
        assert!(c.shift.autopull && !c.shift.out_right && c.shift.in_right);
        assert_eq!(
            (
                c.shift.pull_threshold,
                c.shift.push_threshold,
                c.shift.tx_link
            ),
            (8, 32, Some(1))
        );
        assert!(c.coder.tx && c.coder.rx && c.coder.nrzi && !c.coder.manchester);
        assert_eq!(
            (c.coder.stuff_len, c.coder.bit_steps, c.coder.crc_poly),
            (6, 4, 0x8005)
        );
        let p = assemble(".coder rx crc32 crc_poly32=0x1edc6f41\nnop").unwrap();
        assert!(p.config.coder.crc32);
        assert_eq!(p.config.coder.crc_poly32, 0x1EDC_6F41);
        assert!(assemble(".shift sideways\nnop").is_err());
        assert!(assemble(".coder bit_steps=0\nnop").is_err());
    }

    #[test]
    fn errors() {
        assert!(assemble("set x, 32").is_err());
        assert!(assemble(".side_set 1\nnop").is_err());
        assert!(assemble("jmp nowhere").is_err());
        assert!(assemble("nop [32]").is_err());
    }
}
