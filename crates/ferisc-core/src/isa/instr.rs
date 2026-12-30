//! A whole instruction: an operation, its side-set value and its delay.

use super::Op;
use std::fmt;

/// Bits of the field that the side-set value and the delay share.
const SIDE_DELAY_BITS: u8 = 5;

/// An instruction with its side-set value and delay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Instr {
    pub op: Op,
    /// Value written to the SIDE pins. Required exactly when the program uses side-set.
    pub side: Option<u8>,
    /// Steps to wait after the instruction completes.
    pub delay_steps: u8,
}

impl From<Op> for Instr {
    fn from(op: Op) -> Self {
        Instr {
            op,
            side: None,
            delay_steps: 0,
        }
    }
}

impl Instr {
    /// The instruction word, in a program with `side_count` side-set bits.
    ///
    /// # Errors
    ///
    /// A message that names the operand, side value or delay that does not
    /// fit its field, or the side value that is missing or not expected.
    pub fn to_word(self, side_count: u8) -> Result<u16, String> {
        if side_count > SIDE_DELAY_BITS {
            return Err(format!("side_set takes 0 to 5 bits, got {side_count}"));
        }
        let delay_bits = SIDE_DELAY_BITS - side_count;
        let delay = fitted("delay", self.delay_steps, delay_bits)?;
        let side = side_field(self.side, side_count)?;
        Ok(self.op.to_word()? | (side << delay_bits | delay) << 8)
    }

    /// The instruction that `word` encodes in a program with `side_count`
    /// side-set bits. `None` for a reserved encoding.
    pub fn from_word(word: u16, side_count: u8) -> Option<Instr> {
        let field = (word >> 8 & 31) as u8;
        let delay_bits = SIDE_DELAY_BITS - side_count.min(SIDE_DELAY_BITS);
        Some(Instr {
            op: Op::from_word(word)?,
            side: (side_count > 0).then_some(field >> delay_bits),
            delay_steps: field & ((1 << delay_bits) - 1),
        })
    }
}

impl fmt::Display for Instr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.op)?;
        if let Some(side) = self.side {
            write!(f, " side {side}")?;
        }
        match self.delay_steps {
            0 => Ok(()),
            steps => write!(f, " [{steps}]"),
        }
    }
}

/// `value`, called `what` in the message, when it fits in `bits`.
fn fitted(what: &str, value: u8, bits: u8) -> Result<u16, String> {
    let value = u16::from(value);
    if value >> bits != 0 {
        return Err(format!("{what} {value} does not fit in {bits} bits"));
    }
    Ok(value)
}

/// The side-set field: a value exactly when the program has side-set bits.
fn side_field(side: Option<u8>, side_count: u8) -> Result<u16, String> {
    match (side, side_count) {
        (None, 0) => Ok(0),
        (Some(_), 0) => Err("side used without side_set".into()),
        (None, _) => Err("every instruction needs a side value when side_set is set".into()),
        (Some(value), bits) => fitted("side value", value, bits),
    }
}
