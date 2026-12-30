//! Lowers the statements of a ferisc function to calls on `ferisc::Builder`.
//!
//! Everything that names a state machine register or an instruction becomes
//! an instruction; every other expression is left to Rust and evaluated when
//! the program is built.

mod assignment_lowerer;
mod body_compiler;
mod break_finder;
mod builtin_qualifier;
mod call_lowerer;
mod condition;
mod editor_hinter;
mod for_lowerer;
mod frame;
mod if_lowerer;
mod jump;
mod loop_lowerer;
mod match_lowerer;
mod modifiers;
mod statement_attributes;
mod wait_condition;
mod while_lowerer;
mod while_test;

pub use body_compiler::BodyCompiler;
