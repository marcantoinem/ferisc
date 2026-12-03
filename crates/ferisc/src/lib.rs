//! The ferisc protocol engine from the host's side: its instruction set, a
//! Rust frontend to write programs, and a text assembler.
//!
#![doc = include_str!("../../../docs/frontend.md")]

// Lets the macros name this crate `::ferisc` from inside it too.
extern crate self as ferisc;

pub mod asm;
pub mod builder;
pub mod config;
pub mod isa;
mod program;
pub mod programs;

pub use builder::{BuildError, Builder, Label};
pub use ferisc_macros::{code, fragment, program};
pub use program::Program;

/// One encoded instruction, for the `EXEC` register: `instr!(set(pins, 1))`.
#[macro_export]
macro_rules! instr {
    ($($statement:tt)*) => {
        $crate::code!($($statement)*).single()
    };
}
