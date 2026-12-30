//! The ferisc protocol engine from the host's side: its instruction set, a
//! Rust frontend to write programs, and a text assembler.
//!
//! A [`Program`] comes from the macros, from a [`Builder`] with its
//! [`Label`]s, or from the text of an [`asm::Listing`]; a [`ClockDivider`]
//! sets its rate, and a [`micropython::Module`] exports it.
//!
#![doc = include_str!("../../../docs/frontend.md")]

// Lets the macros name this crate `::ferisc` from inside it too.
extern crate self as ferisc;

pub mod asm;
pub mod builtins;
pub mod micropython;
pub mod programs;
#[cfg(test)]
mod refusals;

pub use ferisc_core::{
    BuildError, Builder, ClockDivider, Fragment, Label, Program, Value, builder, config, isa,
    timing,
};
pub use ferisc_macros::{code, fragment, program};

/// Everything a module of programs needs: `use ferisc::prelude::*;`.
///
/// Brings the macros and the builtin instructions and conditions in scope,
/// so that an editor completes them inside a program. The registers (`x`,
/// `pins`, ...) are left out: a glob import of them would stop ordinary
/// Rust code of the module from using these names for its variables.
pub mod prelude {
    pub use crate::builtins::{
        Condition, Register, Step, WaitOn, dec, gpio, irq, irq_clear, irq_set, jmp_pin, nop,
        osr_empty, pin, place, pull, push, reverse, set, shift_in, shift_out, wait,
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
