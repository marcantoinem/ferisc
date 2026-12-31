//! Builds a `#[program]` while it is compiled, so that a program that can never
//! be built is a compile error rather than a panic on first call.
//!
//! The macro lowers the body to calls on `ferisc::Builder` with ordinary Rust
//! around them (`for`, `if`, `match`, `let`). This module evaluates that code
//! against the same `Builder`, from `ferisc-core`, and so reports exactly what
//! the program would report when called.
//!
//! A function parameter, or a constant from outside the file, is *unknown*. An
//! unknown operand (a delay, a side value, a `set` value...) does not move any
//! instruction: it gets a valid stand-in, and the layout checks (32-word pages,
//! memory size, `place`) still run. When an unknown decides the layout (an
//! `if`, a loop count, `place(n)`, a delay on a jump that could be dropped), or
//! the program calls a fragment of another file, the check stops silently and
//! the program is checked when it is built.

mod builder_call;
mod evaluator;
mod file_items;
mod give_up;
mod layout_checker;
mod parameter_bounds;
mod parameter_sets;
mod program_file;
mod scopes;
mod timing_checker;
mod value;

pub use layout_checker::LayoutChecker;
pub use timing_checker::TimingChecker;
