//! The instruction set and the program builder of ferisc. Use them through
//! the `ferisc` crate; they live here so that `ferisc-macros` can build
//! programs at compile time with the same code.

pub mod builder;
pub mod config;
pub mod isa;
mod program;
pub mod timing;

pub use builder::{BuildError, Builder, Fragment, Label, Value};
pub use program::Program;
