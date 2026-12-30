//! The ferisc instruction set (docs/isa.md): typed instructions,
//! their 16-bit encoding, and the reverse.

use std::fmt;

/// Words in one state machine's program memory.
pub const MEMORY_WORDS: usize = 256;
/// `jmp` reaches the 32-word page of the instruction: its target field holds
/// the address within that page.
pub const PAGE_WORDS: usize = 32;

macro_rules! codes {
    ($(#[$meta:meta])* $name:ident { $($variant:ident = $code:literal => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            /// Field value in the instruction word.
            pub const fn code(self) -> u16 {
                match self { $($name::$variant => $code),+ }
            }

            pub fn from_code(code: u16) -> Option<Self> {
                match code { $($code => Some($name::$variant),)+ _ => None }
            }

            /// Assembler spelling.
            pub const fn name(self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }

            pub fn from_name(name: &str) -> Option<Self> {
                match name { $($text => Some($name::$variant),)+ _ => None }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.name())
            }
        }
    };
}

codes!(
    /// Condition of a `jmp`.
    Cond {
        Always = 0 => "",
        XZero = 1 => "!x",
        XDec = 2 => "x--",
        YZero = 3 => "!y",
        YDec = 4 => "y--",
        XNotY = 5 => "x!=y",
        Pin = 6 => "pin",
        OsrNotEmpty = 7 => "!osre",
    }
);

codes!(
    /// What a `wait` watches.
    WaitSource {
        Gpio = 0 => "gpio",
        Pin = 1 => "pin",
        Irq = 2 => "irq",
        // The shared clock has reached the deadline in Y.
        Time = 3 => "time",
    }
);

codes!(
    /// Source of an `in`.
    InSource {
        Pins = 0 => "pins",
        X = 1 => "x",
        Y = 2 => "y",
        Null = 3 => "null",
        Isr = 6 => "isr",
        Osr = 7 => "osr",
    }
);

codes!(
    /// Destination of an `out`.
    OutDest {
        Pins = 0 => "pins",
        X = 1 => "x",
        Y = 2 => "y",
        Null = 3 => "null",
        Pindirs = 4 => "pindirs",
        Pc = 5 => "pc",
        Isr = 6 => "isr",
    }
);

codes!(
    /// Destination of a `mov`.
    MovDest {
        Pins = 0 => "pins",
        X = 1 => "x",
        Y = 2 => "y",
        Crc = 3 => "crc",
        Pc = 5 => "pc",
        Isr = 6 => "isr",
        Osr = 7 => "osr",
    }
);

codes!(
    /// Operation applied by a `mov` to its source.
    MovOp {
        None = 0 => "",
        Invert = 1 => "~",
        Reverse = 2 => "::",
    }
);

codes!(
    /// Source of a `mov`.
    MovSource {
        Pins = 0 => "pins",
        X = 1 => "x",
        Y = 2 => "y",
        Null = 3 => "null",
        Crc = 4 => "crc",
        Status = 5 => "status",
        Isr = 6 => "isr",
        Osr = 7 => "osr",
        // The shared clock: source 3 with operation 3, so it takes no
        // other operation.
        Time = 27 => "time",
    }
);

codes!(
    /// Destination of a `set`.
    SetDest {
        Pins = 0 => "pins",
        X = 1 => "x",
        Y = 2 => "y",
        Pindirs = 4 => "pindirs",
    }
);

/// One instruction, without its side-set and delay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Op {
    Jmp {
        cond: Cond,
        target: u8,
    },
    Wait {
        polarity: bool,
        source: WaitSource,
        index: u8,
    },
    /// `count` is 1 to 32.
    In {
        source: InSource,
        count: u8,
    },
    /// `count` is 1 to 32.
    Out {
        dest: OutDest,
        count: u8,
    },
    Push {
        if_full: bool,
        block: bool,
    },
    Pull {
        if_empty: bool,
        block: bool,
    },
    Mov {
        dest: MovDest,
        op: MovOp,
        source: MovSource,
    },
    Irq {
        clear: bool,
        index: u8,
    },
    Set {
        dest: SetDest,
        value: u8,
    },
}

impl Op {
    /// `mov y, y`, the conventional no-op.
    pub const NOP: Op = Op::Mov {
        dest: MovDest::Y,
        op: MovOp::None,
        source: MovSource::Y,
    };

    /// The instruction word with an empty side/delay field.
    pub fn encode(self) -> Result<u16, String> {
        let max = |value: u8, max: u8, what: &str| {
            if value > max {
                Err(format!("{what} must be at most {max}, got {value}"))
            } else {
                Ok(u16::from(value))
            }
        };
        let count = |n: u8| match n {
            1..=31 => Ok(u16::from(n)),
            32 => Ok(0),
            _ => Err(format!("bit count must be 1 to 32, got {n}")),
        };
        let (opcode, args) = match self {
            Op::Jmp { cond, target } => (0, cond.code() << 5 | max(target, 31, "address")?),
            Op::Wait {
                polarity,
                source,
                index,
            } => {
                let limit = match source {
                    WaitSource::Irq => 7,
                    WaitSource::Time => 0,
                    _ => 15,
                };
                if source == WaitSource::Time && !polarity {
                    return Err("a wait for the clock waits for the deadline to be reached (polarity 1)".into());
                }
                (
                    1,
                    u16::from(polarity) << 7 | source.code() << 5 | max(index, limit, "index")?,
                )
            }
            Op::In { source, count: n } => (2, source.code() << 5 | count(n)?),
            Op::Out { dest, count: n } => (3, dest.code() << 5 | count(n)?),
            Op::Push { if_full, block } => (4, u16::from(if_full) << 6 | u16::from(block) << 5),
            Op::Pull { if_empty, block } => {
                (4, 1 << 7 | u16::from(if_empty) << 6 | u16::from(block) << 5)
            }
            Op::Mov { op, source: MovSource::Time, .. } if op != MovOp::None => {
                return Err("the clock takes no `mov` operation".into());
            }
            Op::Mov { dest, op, source } => (5, dest.code() << 5 | op.code() << 3 | source.code()),
            Op::Irq { clear, index } => (6, u16::from(clear) << 6 | max(index, 7, "irq index")?),
            Op::Set { dest, value } => (7, dest.code() << 5 | max(value, 31, "set value")?),
        };
        Ok(opcode << 13 | args)
    }

    /// Decodes the opcode and arguments of a word. `None` for reserved encodings.
    pub fn decode(word: u16) -> Option<Op> {
        let args = word & 0xFF;
        let high = args >> 5;
        let low = (args & 31) as u8;
        let count = if low == 0 { 32 } else { low };
        Some(match word >> 13 {
            0 => Op::Jmp {
                cond: Cond::from_code(high)?,
                target: low,
            },
            1 => {
                let source = WaitSource::from_code(high & 3)?;
                if source == WaitSource::Time && (low != 0 || args >> 7 == 0) {
                    return None;
                }
                Op::Wait {
                    polarity: args >> 7 == 1,
                    source,
                    index: low,
                }
            }
            2 => Op::In {
                source: InSource::from_code(high)?,
                count,
            },
            3 => Op::Out {
                dest: OutDest::from_code(high)?,
                count,
            },
            4 if args >> 7 == 0 => Op::Push {
                if_full: args >> 6 & 1 == 1,
                block: args >> 5 & 1 == 1,
            },
            4 => Op::Pull {
                if_empty: args >> 6 & 1 == 1,
                block: args >> 5 & 1 == 1,
            },
            5 if args & 31 == MovSource::Time.code() => Op::Mov {
                dest: MovDest::from_code(high)?,
                op: MovOp::None,
                source: MovSource::Time,
            },
            5 => Op::Mov {
                dest: MovDest::from_code(high)?,
                op: MovOp::from_code(args >> 3 & 3)?,
                source: MovSource::from_code(args & 7)?,
            },
            6 => Op::Irq {
                clear: args >> 6 & 1 == 1,
                index: low & 7,
            },
            _ => Op::Set {
                dest: SetDest::from_code(high)?,
                value: low,
            },
        })
    }

    pub fn is_jump(self) -> bool {
        matches!(self, Op::Jmp { .. })
    }
}

/// Assembler syntax, as accepted by `ferisc::asm::assemble`.
impl fmt::Display for Op {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Op::NOP => write!(f, "nop"),
            Op::Jmp {
                cond: Cond::Always,
                target,
            } => write!(f, "jmp {target}"),
            Op::Jmp { cond, target } => write!(f, "jmp {cond} {target}"),
            Op::Wait {
                polarity,
                source,
                index,
            } => write!(f, "wait {} {source} {index}", u8::from(polarity)),
            Op::In { source, count } => write!(f, "in {source}, {count}"),
            Op::Out { dest, count } => write!(f, "out {dest}, {count}"),
            Op::Push { if_full, block } => {
                write!(
                    f,
                    "push{}{}",
                    if if_full { " iffull" } else { "" },
                    if block { "" } else { " noblock" }
                )
            }
            Op::Pull { if_empty, block } => {
                write!(
                    f,
                    "pull{}{}",
                    if if_empty { " ifempty" } else { "" },
                    if block { "" } else { " noblock" }
                )
            }
            Op::Mov { dest, op, source } => write!(f, "mov {dest}, {op}{source}"),
            Op::Irq { clear, index } => {
                write!(f, "irq {}{index}", if clear { "clear " } else { "" })
            }
            Op::Set { dest, value } => write!(f, "set {dest}, {value}"),
        }
    }
}

/// An instruction with its side-set value and delay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Instr {
    pub op: Op,
    /// Value written to the SIDE pins. Required exactly when the program uses side-set.
    pub side: Option<u8>,
    /// Delay steps after the instruction completes.
    pub delay: u8,
}

impl From<Op> for Instr {
    fn from(op: Op) -> Self {
        Instr {
            op,
            side: None,
            delay: 0,
        }
    }
}

impl Instr {
    /// Encodes for a program with `side_count` side-set bits.
    pub fn encode(self, side_count: u8) -> Result<u16, String> {
        if side_count > 5 {
            return Err(format!("side_set takes 0 to 5 bits, got {side_count}"));
        }
        let delay_bits = 5 - side_count;
        if u16::from(self.delay) >= 1 << delay_bits {
            return Err(format!(
                "delay {} does not fit in {delay_bits} bits",
                self.delay
            ));
        }
        let side = match (self.side, side_count) {
            (None, 0) => 0,
            (Some(_), 0) => return Err("side used without side_set".into()),
            (None, _) => {
                return Err("every instruction needs a side value when side_set is set".into());
            }
            (Some(v), n) => {
                if u16::from(v) >= 1 << n {
                    return Err(format!("side value {v} does not fit in {n} bits"));
                }
                u16::from(v)
            }
        };
        Ok(self.op.encode()? | (side << delay_bits | u16::from(self.delay)) << 8)
    }

    pub fn decode(word: u16, side_count: u8) -> Option<Instr> {
        let field = (word >> 8 & 31) as u8;
        let delay_bits = 5 - side_count.min(5);
        Some(Instr {
            op: Op::decode(word)?,
            side: (side_count > 0).then_some(field >> delay_bits),
            delay: field & ((1 << delay_bits) - 1),
        })
    }
}

impl fmt::Display for Instr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.op)?;
        if let Some(side) = self.side {
            write!(f, " side {side}")?;
        }
        if self.delay > 0 {
            write!(f, " [{}]", self.delay)?;
        }
        Ok(())
    }
}
