//! An assembled program and what the host needs to load and start it.

use crate::clock_divider::ClockDivider;
use crate::config::{Config, Pins, Registers};
use crate::isa::{Instr, MEMORY_WORDS, Op, PAGE_WORDS};
use crate::timing::FlowStep;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// Position Usage: by address, from `origin`.
    pub instructions: Vec<u16>,
    pub side_count: u8,
    pub wrap_bottom: u8,
    pub wrap_top: u8,
    /// Keyed Usage: the address of each exported label.
    pub labels: HashMap<String, u8>,
    /// Address of the first instruction: 0 unless
    /// [`Program::relocated_by_words`].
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
            shiftctrl: self.config.shift.to_shiftctrl(),
            pinctrl: self.pinctrl(pins),
            codectrl: self.config.coder.to_codectrl(),
            crcpoly: self.config.coder.to_crcpoly(),
        }
    }

    /// Like [`registers`](Self::registers), with the clock divider for one
    /// step at `step_hz` from a `clk_hz` system clock, fraction included (see
    /// [`ClockDivider`]).
    ///
    /// # Assumptions
    ///
    /// A step lasts 1 to 65,536 cycles of the system clock.
    ///
    /// # Panics
    ///
    /// When a step is shorter or longer than that.
    pub fn registers_at(&self, clk_hz: u64, step_hz: u64, pins: Pins) -> Registers {
        let divider = ClockDivider::from_rates(clk_hz, step_hz)
            .unwrap_or_else(|| panic!("no clock divider for {step_hz} Hz steps from {clk_hz} Hz"));
        Registers {
            clkdiv: divider.to_clkdiv(),
            ..self.registers(0, pins)
        }
    }

    /// The address of the label `name`.
    ///
    /// # Panics
    ///
    /// When the program exports no such label.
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
    ///
    /// # Panics
    ///
    /// When the program has another length.
    pub fn single(&self) -> u16 {
        assert_eq!(self.len(), 1, "expected exactly one instruction:\n{self}");
        self.instructions[0]
    }

    /// The same program placed `offset` words further in instruction memory:
    /// `jmp` targets, wrap addresses and labels move with it.
    ///
    /// # Assumptions
    ///
    /// - The program fits in instruction memory at its new place.
    /// - Every `jmp` and its target end up in the same 32-word page.
    /// - With an `offset`, the program has no `out pc` or `mov pc`: the
    ///   addresses it computes at run time are those it was built for.
    ///
    /// # Panics
    ///
    /// When one of these does not hold.
    pub fn relocated_by_words(&self, offset: u8) -> Program {
        let computed = self.instrs().flatten().any(|instr| instr.op.writes_pc());
        assert!(
            offset == 0 || !computed,
            "this program jumps with `mov pc` or `out pc` to addresses computed for where it was built: it cannot move"
        );
        let origin = usize::from(self.origin) + usize::from(offset);
        assert!(
            origin + self.len() <= MEMORY_WORDS,
            "a {}-instruction program does not fit at address {offset}",
            self.len()
        );
        let moved = |(name, address): (&String, &u8)| (name.clone(), address + offset);
        Program {
            instructions: (usize::from(self.origin)..)
                .zip(&self.instructions)
                .map(|(at, &word)| relocated_word(word, at, offset))
                .collect(),
            side_count: self.side_count,
            wrap_bottom: self.wrap_bottom + offset,
            wrap_top: self.wrap_top + offset,
            labels: self.labels.iter().map(moved).collect(),
            origin: origin as u8,
            config: self.config,
        }
    }

    /// Decoded instructions, in program order; `None` for reserved encodings.
    pub fn instrs(&self) -> impl Iterator<Item = Option<Instr>> {
        self.instructions
            .iter()
            .map(|&word| Instr::from_word(word, self.side_count))
    }

    /// The control flow that [`timing`](crate::timing) assumes, in program
    /// order.
    ///
    /// # Panics
    ///
    /// When a word is a reserved encoding.
    pub fn control_flow(&self) -> impl Iterator<Item = FlowStep> {
        (usize::from(self.origin)..)
            .zip(self.instrs())
            .map(|(at, instr)| FlowStep::from_instr(self, at, instr.expect("a valid instruction")))
    }
}

impl Program {
    /// The names of the labels at `address`, in alphabetical order.
    fn labels_at_address(&self, address: u8) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .labels
            .iter()
            .filter(|&(_, &at)| at == address)
            .map(|(name, _)| name.as_str())
            .collect();
        names.sort_unstable();
        names
    }

    /// The instruction `word` at `address`, a `jmp` naming its target by its
    /// distance from the start of the program.
    fn listed_instr(&self, word: u16, address: u8) -> Option<Instr> {
        let instr = Instr::from_word(word, self.side_count)?;
        let Op::Jmp { cond, target } = instr.op else {
            return Some(instr);
        };
        let page = usize::from(address) / PAGE_WORDS * PAGE_WORDS;
        let landing = page + usize::from(target);
        let target = landing.wrapping_sub(usize::from(self.origin)) as u8;
        Some(Instr {
            op: Op::Jmp { cond, target },
            ..instr
        })
    }
}

/// Assembler listing. Assembling it again gives the same program back
/// (at address 0: the listing is position independent).
impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.side_count > 0 {
            writeln!(f, ".side_set {}", self.side_count)?;
        }
        for (address, &word) in (self.origin..=u8::MAX).zip(&self.instructions) {
            write_if(f, address == self.wrap_bottom, ".wrap_target")?;
            for name in self.labels_at_address(address) {
                writeln!(f, "{name}:")?;
            }
            match self.listed_instr(word, address) {
                Some(instr) => writeln!(f, "    {instr}")?,
                None => writeln!(f, "    ; reserved encoding {word:#06x}")?,
            }
            write_if(f, address == self.wrap_top, ".wrap")?;
        }
        Ok(())
    }
}

/// Writes the line `directive` when `present`.
fn write_if(f: &mut fmt::Formatter<'_>, present: bool, directive: &str) -> fmt::Result {
    match present {
        true => writeln!(f, "{directive}"),
        false => Ok(()),
    }
}

/// The instruction `word` of address `at`, `offset` words further. Panics
/// when it is a `jmp` that would leave its 32-word page.
fn relocated_word(word: u16, at: usize, offset: u8) -> u16 {
    if word >> 13 != 0 {
        return word;
    }
    let offset = usize::from(offset);
    let landing = at / PAGE_WORDS * PAGE_WORDS + usize::from(word & 31) + offset;
    let at = at + offset;
    assert_eq!(
        landing / PAGE_WORDS,
        at / PAGE_WORDS,
        "relocated by {offset}, the jmp at {at} would leave its 32-word page"
    );
    word & !31 | (landing % PAGE_WORDS) as u16
}
