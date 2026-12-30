//! Builds a `#[program]` while it is compiled, so that a program that can
//! never be built is a compile error rather than a panic on first call.
//!
//! The macro lowers the body to calls on `ferisc::Builder` with ordinary
//! Rust around them (`for` loops unrolled at build time, `if`, `match`,
//! `let`). This module evaluates that code against the very `Builder` of the
//! `ferisc` crate (from `ferisc-core`, which both crates use), so it
//! reports exactly what the program would report when called.
//!
//! What the macro cannot know, a function parameter or a constant from
//! outside the function, is *unknown*. An unknown that only fills an
//! operand (a delay, a side value, a `set` value...) does not move any
//! instruction: it is given a valid stand-in value, and the layout checks
//! (32-word pages, memory size, `place`) still run. When an unknown decides
//! the layout (an `if`, a loop count, `place(n)`, a delay on a jump, which
//! decides whether the jump can be dropped) or the program calls a fragment
//! of another file, the check stops silently and the program is checked when
//! it is built.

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
