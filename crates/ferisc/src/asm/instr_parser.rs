use super::number::Number;
use crate::isa::{
    Cond, InSource, Instr, MovDest, MovOp, MovSource, Op, OutDest, PAGE_WORDS, SetDest, WaitSource,
};
use std::collections::HashMap;

/// The largest value of a field of 5 bits.
const MAX_FIELD: u8 = 31;

const MAX_BIT_COUNT: u8 = 32;

const LAST_IRQ_INDEX: u8 = 7;

/// The polarity of a wait for a high level.
const HIGH: u8 = 1;

/// The option of a `push` that waits for a full ISR.
const IF_FULL: &str = "iffull";

/// The option of a `pull` that waits for an empty OSR.
const IF_EMPTY: &str = "ifempty";

/// Parses instructions that name the labels of a program.
pub struct InstrParser<'a> {
    /// Keyed Usage: the address of each label.
    labels: &'a HashMap<String, u8>,
}

impl<'a> InstrParser<'a> {
    pub fn new(labels: &'a HashMap<String, u8>) -> Self {
        InstrParser { labels }
    }

    /// The instruction `text`, at `address`.
    pub fn parse(&self, text: &str, address: usize) -> Result<Instr, String> {
        let (text, delay_steps) = split_delay(text)?;
        let (op, side) = match text.split_once(" side ") {
            Some((op, side)) => (op, Some(number_up_to(side, MAX_FIELD, "side value")?)),
            None => (text.as_str(), None),
        };
        Ok(Instr {
            op: self.op(op.trim(), address)?,
            side,
            delay_steps,
        })
    }
}

impl InstrParser<'_> {
    fn op(&self, text: &str, address: usize) -> Result<Op, String> {
        let (mnemonic, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        match mnemonic {
            "nop" => Ok(Op::NOP),
            "jmp" => self.jmp(rest, address),
            "wait" => wait(rest),
            "in" => shift_in(rest),
            "out" => shift_out(rest),
            "push" => push(rest),
            "pull" => pull(rest),
            "mov" => mov(rest),
            "irq" => irq(rest),
            "set" => set(rest),
            other => Err(format!("unknown instruction `{other}`")),
        }
    }

    /// Both `jmp x-- loop` and `jmp x--, loop` are accepted.
    fn jmp(&self, text: &str, address: usize) -> Result<Op, String> {
        let words: Vec<&str> = text
            .split([',', ' ', '\t'])
            .filter(|word| !word.is_empty())
            .collect();
        let (cond, target) = match words.as_slice() {
            [target] => (Cond::Always, target),
            [cond, target] => (condition(cond)?, target),
            _ => return Err("jmp takes [condition,] target".into()),
        };
        Ok(Op::Jmp {
            cond,
            target: self.target(target, address)?,
        })
    }

    /// The place in its page of the label or address `name`, for a `jmp` at
    /// `from`.
    fn target(&self, name: &str, from: usize) -> Result<u8, String> {
        let label = self.labels.get(name).copied();
        let target = label
            .or_else(|| number_up_to(name, u8::MAX, "address").ok())
            .ok_or_else(|| format!("unknown label `{name}`"))?;
        if usize::from(target) / PAGE_WORDS != from / PAGE_WORDS {
            return Err(format!(
                "jmp to {name} ({target}) leaves the 32-word page of this instruction ({from}); use `mov pc` or `out pc`"
            ));
        }
        Ok(target % PAGE_WORDS as u8)
    }
}

/// Takes `[delay]` out of an instruction.
fn split_delay(text: &str) -> Result<(String, u8), String> {
    let Some((before, rest)) = text.split_once('[') else {
        return Ok((text.to_string(), 0));
    };
    let (delay, after) = rest.split_once(']').ok_or("missing `]`")?;
    Ok((
        format!("{before}{after}"),
        number_up_to(delay, MAX_FIELD, "delay")?,
    ))
}

fn number_up_to(text: &str, max: u8, what: &str) -> Result<u8, String> {
    Number::from_text(text)?.at_most(max, what)
}

fn bit_count(text: &str) -> Result<u8, String> {
    number_up_to(text, MAX_BIT_COUNT, "bit count")
}

fn irq_index(text: &str) -> Result<u8, String> {
    number_up_to(text, LAST_IRQ_INDEX, "irq index")
}

/// The operand `name`, that `from_name` knows; `role` says what it is.
fn operand<T>(from_name: fn(&str) -> Option<T>, name: &str, role: &str) -> Result<T, String> {
    from_name(name).ok_or_else(|| format!("unknown {role} `{name}`"))
}

/// The two arguments of an instruction, separated by a comma; `usage` is the
/// message without them.
fn two_args<'a>(text: &'a str, usage: &str) -> Result<(&'a str, &'a str), String> {
    text.split_once(',')
        .filter(|(_, second)| !second.contains(','))
        .map(|(first, second)| (first.trim(), second.trim()))
        .ok_or_else(|| usage.into())
}

fn condition(name: &str) -> Result<Cond, String> {
    Cond::from_name(name)
        .filter(|&cond| cond != Cond::Always)
        .ok_or_else(|| format!("unknown jmp condition `{name}`"))
}

/// `wait <polarity> <gpio|pin|irq> <index>`, or `wait 1 time 0`.
fn wait(text: &str) -> Result<Op, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let [polarity, source, index] = words.as_slice() else {
        return Err("wait takes polarity, source and index".into());
    };
    Ok(Op::Wait {
        polarity: number_up_to(polarity, HIGH, "polarity")? == HIGH,
        source: operand(WaitSource::from_name, source, "wait source")?,
        index: number_up_to(index, MAX_FIELD, "index")?,
    })
}

fn shift_in(text: &str) -> Result<Op, String> {
    let (source, count) = two_args(text, "in takes source, bit count")?;
    Ok(Op::In {
        source: operand(InSource::from_name, source, "in source")?,
        count: bit_count(count)?,
    })
}

fn shift_out(text: &str) -> Result<Op, String> {
    let (dest, count) = two_args(text, "out takes destination, bit count")?;
    Ok(Op::Out {
        dest: operand(OutDest::from_name, dest, "out destination")?,
        count: bit_count(count)?,
    })
}

fn push(text: &str) -> Result<Op, String> {
    let (if_full, block) = fifo_options(text, "push", IF_FULL)?;
    Ok(Op::Push { if_full, block })
}

fn pull(text: &str) -> Result<Op, String> {
    let (if_empty, block) = fifo_options(text, "pull", IF_EMPTY)?;
    Ok(Op::Pull { if_empty, block })
}

/// Whether a `push` or `pull` has the option `conditional`, and whether it
/// stalls.
fn fifo_options(text: &str, mnemonic: &str, conditional: &str) -> Result<(bool, bool), String> {
    let (mut is_conditional, mut block) = (false, true);
    for word in text.split_whitespace() {
        match word {
            "block" => block = true,
            "noblock" => block = false,
            _ if word == conditional => is_conditional = true,
            other => return Err(format!("unknown {mnemonic} option `{other}`")),
        }
    }
    Ok((is_conditional, block))
}

fn mov(text: &str) -> Result<Op, String> {
    let (dest, source) = two_args(text, "mov takes destination, source")?;
    let (op, source) = match source.as_bytes() {
        [b'~' | b'!', ..] => (MovOp::Invert, source[1..].trim()),
        [b':', b':', ..] => (MovOp::Reverse, source[2..].trim()),
        _ => (MovOp::None, source),
    };
    Ok(Op::Mov {
        dest: operand(MovDest::from_name, dest, "mov destination")?,
        op,
        source: operand(MovSource::from_name, source, "mov source")?,
    })
}

fn irq(text: &str) -> Result<Op, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let (clear, index) = match words.as_slice() {
        ["clear", index] => (true, index),
        ["set", index] | [index] => (false, index),
        _ => return Err("irq takes [set|clear] index".into()),
    };
    Ok(Op::Irq {
        clear,
        index: irq_index(index)?,
    })
}

fn set(text: &str) -> Result<Op, String> {
    let (dest, value) = two_args(text, "set takes destination, value")?;
    Ok(Op::Set {
        dest: operand(SetDest::from_name, dest, "set destination")?,
        value: number_up_to(value, MAX_FIELD, "set value")?,
    })
}
