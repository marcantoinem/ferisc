//! The ferisc protocol engine from the host's side: its instruction set, a
//! Rust frontend to write programs, and a text assembler.
//!
#![doc = include_str!("../../../docs/frontend.md")]

// Lets the macros name this crate `::ferisc` from inside it too.
extern crate self as ferisc;

pub mod asm;
pub mod builder;
pub mod builtins;
pub mod config;
pub mod isa;
mod program;
pub mod programs;

pub use builder::{BuildError, Builder, Fragment, Label, Value};
pub use ferisc_macros::{code, fragment, program};
pub use program::Program;

/// Everything a module of programs needs: `use ferisc::prelude::*;`.
///
/// Brings the macros and the builtin instructions and conditions in scope,
/// so that an editor completes them inside a program. The registers (`x`,
/// `pins`, ...) are left out: a glob import of them would stop ordinary
/// Rust code of the module from using these names for its variables.
pub mod prelude {
    pub use crate::builtins::{
        Condition, Register, Step, WaitOn, dec, gpio, irq, irq_clear, irq_set, jmp_pin, nop, osr_empty, pin, place,
        pull, push, reverse, set, shift_in, shift_out, wait,
    };
    pub use crate::{Program, code, fragment, instr, program};
}

/// One encoded instruction, for the `EXEC` register: `instr!(set(pins, 1))`.
#[macro_export]
macro_rules! instr {
    ($($statement:tt)*) => {
        $crate::code!($($statement)*).single()
    };
}
