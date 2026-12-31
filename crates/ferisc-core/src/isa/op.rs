use super::{Cond, InSource, MovDest, MovOp, MovSource, OutDest, PAGE_WORDS, SetDest, WaitSource};
use std::fmt;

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
    ///
    /// # Errors
    ///
    /// A message that names the operand that does not fit its field, or the
    /// operation that the shared clock does not take.
    pub fn to_word(self) -> Result<u16, String> {
        let (opcode, args) = match self {
            Op::Jmp { cond, target } => (
                0,
                cond.to_code() << 5 | at_most("address", target, LAST_IN_PAGE)?,
            ),
            Op::Wait {
                polarity,
                source,
                index,
            } => (1, wait_args(polarity, source, index)?),
            Op::In { source, count } => (2, source.to_code() << 5 | bit_count_field(count)?),
            Op::Out { dest, count } => (3, dest.to_code() << 5 | bit_count_field(count)?),
            Op::Push { if_full, block } => (4, fifo_args(if_full, block)),
            Op::Pull { if_empty, block } => (4, PULL | fifo_args(if_empty, block)),
            Op::Mov { dest, op, source } => (5, dest.to_code() << 5 | mov_args(op, source)?),
            Op::Irq { clear, index } => (
                6,
                u16::from(clear) << 6 | at_most("irq index", index, LAST_IRQ_INDEX)?,
            ),
            Op::Set { dest, value } => (
                7,
                dest.to_code() << 5 | at_most("set value", value, MAX_SET_VALUE)?,
            ),
        };
        Ok(opcode << 13 | args)
    }

    /// The operation that the opcode and arguments of `word` encode. `None`
    /// for a reserved encoding.
    pub fn from_word(word: u16) -> Option<Op> {
        let args = word & 0xFF;
        let high = args >> 5;
        let low = (args & 31) as u8;
        match word >> 13 {
            0 => Some(Op::Jmp {
                cond: Cond::from_code(high)?,
                target: low,
            }),
            1 => Op::from_wait_args(args),
            2 => Some(Op::In {
                source: InSource::from_code(high)?,
                count: bit_count(low),
            }),
            3 => Some(Op::Out {
                dest: OutDest::from_code(high)?,
                count: bit_count(low),
            }),
            4 if args & PULL == 0 => Some(Op::Push {
                if_full: has_bit(args, 6),
                block: has_bit(args, 5),
            }),
            4 => Some(Op::Pull {
                if_empty: has_bit(args, 6),
                block: has_bit(args, 5),
            }),
            5 => Op::from_mov_args(args),
            6 => Some(Op::Irq {
                clear: has_bit(args, 6),
                index: low & 7,
            }),
            _ => Some(Op::Set {
                dest: SetDest::from_code(high)?,
                value: low,
            }),
        }
    }

    /// Whether the operation writes output pins or pin directions, other
    /// than through side-set.
    pub fn writes_pins(self) -> bool {
        matches!(
            self,
            Op::Out {
                dest: OutDest::Pins | OutDest::Pindirs,
                ..
            } | Op::Set {
                dest: SetDest::Pins | SetDest::Pindirs,
                ..
            } | Op::Mov {
                dest: MovDest::Pins,
                ..
            }
        )
    }

    /// Whether what the operation does depends on the level of an input pin
    /// at the step it starts.
    pub fn samples_pins(self) -> bool {
        matches!(
            self,
            Op::In {
                source: InSource::Pins,
                ..
            } | Op::Mov {
                source: MovSource::Pins,
                ..
            } | Op::Jmp {
                cond: Cond::Pin,
                ..
            }
        )
    }

    /// Whether the operation writes `pc`: it goes to an address computed at
    /// run time.
    pub fn writes_pc(self) -> bool {
        matches!(
            self,
            Op::Out {
                dest: OutDest::Pc,
                ..
            } | Op::Mov {
                dest: MovDest::Pc,
                ..
            }
        )
    }
}

impl Op {
    fn from_wait_args(args: u16) -> Option<Op> {
        let polarity = has_bit(args, 7);
        let source = WaitSource::from_code(args >> 5 & 3)?;
        let index = (args & 31) as u8;
        if source == WaitSource::Time && (index != 0 || !polarity) {
            return None;
        }
        Some(Op::Wait {
            polarity,
            source,
            index,
        })
    }

    fn from_mov_args(args: u16) -> Option<Op> {
        let dest = MovDest::from_code(args >> 5)?;
        match args & 31 {
            low if low == MovSource::Time.to_code() => Some(Op::Mov {
                dest,
                op: MovOp::None,
                source: MovSource::Time,
            }),
            low => Some(Op::Mov {
                dest,
                op: MovOp::from_code(low >> 3)?,
                source: MovSource::from_code(low & 7)?,
            }),
        }
    }
}

/// Assembler syntax, as `ferisc::asm` reads it.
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
                    word_if(if_full, " iffull"),
                    word_if(!block, NOBLOCK)
                )
            }
            Op::Pull { if_empty, block } => {
                write!(
                    f,
                    "pull{}{}",
                    word_if(if_empty, " ifempty"),
                    word_if(!block, NOBLOCK)
                )
            }
            Op::Mov { dest, op, source } => write!(f, "mov {dest}, {op}{source}"),
            Op::Irq { clear, index } => write!(f, "irq {}{index}", word_if(clear, "clear ")),
            Op::Set { dest, value } => write!(f, "set {dest}, {value}"),
        }
    }
}

/// The argument bit that tells a `pull` from a `push`.
const PULL: u16 = 1 << 7;
/// The highest target that `jmp` encodes.
const LAST_IN_PAGE: u8 = PAGE_WORDS as u8 - 1;

const LAST_IRQ_INDEX: u8 = 7;

const MAX_SET_VALUE: u8 = 31;
/// The option of a `push` or `pull` that does not stall.
const NOBLOCK: &str = " noblock";

/// `value`, called `what` in the message, when it is at most `max`.
fn at_most(what: &str, value: u8, max: u8) -> Result<u16, String> {
    if value > max {
        return Err(format!("{what} must be at most {max}, got {value}"));
    }
    Ok(u16::from(value))
}

/// The field of a bit count: 32 is encoded as 0.
fn bit_count_field(count: u8) -> Result<u16, String> {
    match count {
        1..=31 => Ok(u16::from(count)),
        32 => Ok(0),
        _ => Err(format!("bit count must be 1 to 32, got {count}")),
    }
}

/// The reverse of [`bit_count_field`].
fn bit_count(field: u8) -> u8 {
    match field {
        0 => 32,
        count => count,
    }
}

fn has_bit(args: u16, bit: u16) -> bool {
    args >> bit & 1 == 1
}

fn fifo_args(conditional: bool, block: bool) -> u16 {
    u16::from(conditional) << 6 | u16::from(block) << 5
}

fn wait_args(polarity: bool, source: WaitSource, index: u8) -> Result<u16, String> {
    if source == WaitSource::Time && !polarity {
        return Err(
            "a wait for the clock waits for the deadline to be reached (polarity 1)".into(),
        );
    }
    let last_index = match source {
        WaitSource::Gpio | WaitSource::Pin => 15,
        WaitSource::Irq => 7,
        WaitSource::Time => 0,
    };
    Ok(u16::from(polarity) << 7 | source.to_code() << 5 | at_most("index", index, last_index)?)
}

fn mov_args(op: MovOp, source: MovSource) -> Result<u16, String> {
    if source == MovSource::Time && op != MovOp::None {
        return Err("the clock takes no `mov` operation".into());
    }
    Ok(op.to_code() << 3 | source.to_code())
}

/// `word` where `present`, nothing elsewhere.
fn word_if(present: bool, word: &'static str) -> &'static str {
    match present {
        true => word,
        false => "",
    }
}
