//! The ferisc instruction set (docs/isa.md): typed instructions,
//! their 16-bit encoding, and the reverse.

mod instr;
mod memory;
mod op;
mod operand;

pub use instr::Instr;
pub use memory::{MEMORY_WORDS, PAGE_WORDS};
pub use op::Op;
pub use operand::{Cond, InSource, MovDest, MovOp, MovSource, OutDest, SetDest, WaitSource};
