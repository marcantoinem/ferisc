//! An assembled program and what the host needs to load and start it.

use crate::config::{Config, Pins, Registers, clock_divider};
use crate::isa::{Instr, MEMORY_WORDS, Op, PAGE_WORDS};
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
    /// The state machine settings the program expects.
    pub config: Config,
}

impl Program {
    /// `EXECCTRL` value with this program's wrap settings and the given jmp
    /// pin, or the program's `jmp_irq` flag, and its `wait_timeout`.
    pub fn execctrl(&self, jmp_pin: u8) -> u32 {
        let jmp = match self.config.jmp_irq {
            Some(flag) => u32::from(flag & 7) | 1 << 4,
            None => u32::from(jmp_pin & 15),
        };
        u32::from(self.wrap_bottom)
            | u32::from(self.wrap_top) << 8
            | jmp << 16
            | u32::from(self.config.wait_timeout) << 21
    }

    /// `PINCTRL` value: the program's group sizes at the given pins.
    pub fn pinctrl(&self, pins: Pins) -> u32 {
        u32::from(pins.out_base & 15)
            | u32::from(self.config.out_count & 31) << 4
            | u32::from(pins.set_base & 15) << 9
            | u32::from(self.config.set_count & 7) << 13
            | u32::from(pins.side_base & 15) << 16
            | u32::from(self.side_count & 7) << 20
            | u32::from(pins.in_base & 15) << 24
    }

    /// The control registers of a state machine that runs this program on
    /// the given pins, one step every `clkdiv + 1` system clock cycles.
    pub fn registers(&self, clkdiv: u16, pins: Pins) -> Registers {
        Registers {
            clkdiv: u32::from(clkdiv),
            execctrl: self.execctrl(pins.jmp_pin),
            shiftctrl: self.config.shift.shiftctrl(),
            pinctrl: self.pinctrl(pins),
            codectrl: self.config.coder.codectrl(),
            crcpoly: self.config.coder.crcpoly(),
        }
    }

    /// Like [`registers`](Self::registers), with the clock divider for one
    /// step at `step_hz` from a `clk_hz` system clock, fraction included (see
    /// [`clock_divider`]). Panics when the rate is out of reach (a step
    /// faster than the clock, or slower than 65,536 cycles).
    pub fn registers_at(&self, clk_hz: u64, step_hz: u64, pins: Pins) -> Registers {
        let clkdiv = clock_divider(clk_hz, step_hz)
            .unwrap_or_else(|| panic!("no clock divider for {step_hz} Hz steps from {clk_hz} Hz"));
        Registers {
            clkdiv,
            ..self.registers(0, pins)
        }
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
    /// `jmp` targets, wrap addresses and labels move with it. Panics if a
    /// `jmp` and its target end up in different 32-word pages, or if the
    /// program has an `out pc` or `mov pc`: the addresses it computes at run
    /// time assume the place it was built for.
    pub fn relocated(&self, offset: u8) -> Program {
        let computed = self.instructions.iter().any(|&word| {
            matches!(
                crate::isa::Op::decode(word),
                Some(
                    crate::isa::Op::Mov {
                        dest: crate::isa::MovDest::Pc,
                        ..
                    } | crate::isa::Op::Out {
                        dest: crate::isa::OutDest::Pc,
                        ..
                    }
                )
            )
        });
        assert!(
            offset == 0 || !computed,
            "this program jumps with `mov pc` or `out pc` to addresses computed for where it was built: it cannot move"
        );
        assert!(
            self.len() + usize::from(self.origin) + usize::from(offset) <= MEMORY_WORDS,
            "a {}-instruction program does not fit at address {offset}",
            self.len()
        );
        let instructions = self
            .instructions
            .iter()
            .enumerate()
            .map(|(index, &word)| {
                if word >> 13 != 0 {
                    return word;
                }
                let from = usize::from(self.origin) + index;
                let target =
                    from / PAGE_WORDS * PAGE_WORDS + usize::from(word & 31) + usize::from(offset);
                let at = from + usize::from(offset);
                assert_eq!(
                    target / PAGE_WORDS,
                    at / PAGE_WORDS,
                    "relocated by {offset}, the jmp at {at} would leave its 32-word page"
                );
                word & !31 | (target % PAGE_WORDS) as u16
            })
            .collect();
        Program {
            instructions,
            side_count: self.side_count,
            wrap_bottom: self.wrap_bottom + offset,
            wrap_top: self.wrap_top + offset,
            labels: self
                .labels
                .iter()
                .map(|(name, address)| (name.clone(), address + offset))
                .collect(),
            origin: self.origin + offset,
            config: self.config,
        }
    }

    /// Decoded instructions; `None` for reserved encodings.
    pub fn decode(&self) -> Vec<Option<Instr>> {
        self.instructions
            .iter()
            .map(|&word| Instr::decode(word, self.side_count))
            .collect()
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
                Some(Instr {
                    op: Op::Jmp { cond, target },
                    side,
                    delay,
                }) => {
                    let page = usize::from(address) / PAGE_WORDS * PAGE_WORDS;
                    let target = (page + usize::from(target)).wrapping_sub(usize::from(base)) as u8;
                    let op = Op::Jmp { cond, target };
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
