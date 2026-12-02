//! An assembled program and what the host needs to load and start it.

use crate::isa::{Instr, MEMORY_WORDS, Op};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub instructions: Vec<u16>,
    pub side_count: u8,
    pub wrap_bottom: u8,
    pub wrap_top: u8,
    pub labels: HashMap<String, u8>,
    /// Address of the first instruction: 0 unless [`Program::relocated`].
    pub origin: u8,
}

impl Program {
    /// `EXECCTRL` value with this program's wrap settings and the given jmp pin.
    pub fn execctrl(&self, jmp_pin: u8) -> u32 {
        u32::from(self.wrap_bottom) | u32::from(self.wrap_top) << 8 | u32::from(jmp_pin & 15) << 16
    }

    pub fn label(&self, name: &str) -> u8 {
        self.labels[name]
    }

    pub fn len(&self) -> usize {
        self.instructions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.instructions.is_empty()
    }

    /// The instruction of a one-instruction program, for `EXEC`.
    pub fn single(&self) -> u16 {
        assert_eq!(self.len(), 1, "expected exactly one instruction:\n{self}");
        self.instructions[0]
    }

    /// The same program placed `offset` words further in instruction memory:
    /// `jmp` targets, wrap addresses and labels move with it. Addresses
    /// computed at run time (`out pc`, `mov pc`) are the program's business.
    pub fn relocated(&self, offset: u8) -> Program {
        assert!(
            self.len() + usize::from(self.origin + offset) <= MEMORY_WORDS,
            "a {}-instruction program does not fit at address {offset}",
            self.len()
        );
        let instructions = self
            .instructions
            .iter()
            .map(|&word| if word >> 13 == 0 { word + u16::from(offset) } else { word })
            .collect();
        Program {
            instructions,
            side_count: self.side_count,
            wrap_bottom: self.wrap_bottom + offset,
            wrap_top: self.wrap_top + offset,
            labels: self.labels.iter().map(|(name, address)| (name.clone(), address + offset)).collect(),
            origin: self.origin + offset,
        }
    }

    /// Decoded instructions; `None` for reserved encodings.
    pub fn decode(&self) -> Vec<Option<Instr>> {
        self.instructions.iter().map(|&word| Instr::decode(word, self.side_count)).collect()
    }
}

/// Assembler listing. Assembling it again gives the same program back
/// (at address 0: the listing is position independent).
impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.side_count > 0 {
            writeln!(f, ".side_set {}", self.side_count)?;
        }
        let mut names: Vec<(&String, &u8)> = self.labels.iter().collect();
        names.sort_by_key(|&(name, address)| (address, name));
        let base = self.origin;
        for (index, &word) in self.instructions.iter().enumerate() {
            let address = index as u8 + base;
            if address == self.wrap_bottom {
                writeln!(f, ".wrap_target")?;
            }
            for (name, _) in names.iter().filter(|&&(_, &a)| a == address) {
                writeln!(f, "{name}:")?;
            }
            match Instr::decode(word, self.side_count) {
                Some(Instr { op: Op::Jmp { cond, target }, side, delay }) => {
                    let op = Op::Jmp { cond, target: target.wrapping_sub(base) & 31 };
                    writeln!(f, "    {}", Instr { op, side, delay })?
                }
                Some(instr) => writeln!(f, "    {instr}")?,
                None => writeln!(f, "    ; reserved encoding {word:#06x}")?,
            }
            if address == self.wrap_top {
                writeln!(f, ".wrap")?;
            }
        }
        Ok(())
    }
}
