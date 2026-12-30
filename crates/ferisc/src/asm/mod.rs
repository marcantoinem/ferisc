//! Text assembler for the ferisc instruction set (docs/isa.md).
//!
//! Programs written in Rust with [`crate::program`] do not need it; it stays
//! for listings ([`Program`](crate::Program) prints as assembler) and for tools that take text.
//!
//! Syntax, one statement per line, `;` or `//` starts a comment:
//!
//! ```text
//! .side_set 1          ; side-set bits used by this program (0 to 5)
//! .wrap_target         ; next instruction is wrap_bottom
//! label:
//!     set pindirs, 1
//!     out pins, 1   side 0 [3]
//!     jmp x-- label
//! .wrap                ; previous instruction is wrap_top
//! ```
//!
//! The other program options of `#[program(...)]` are directives too, with
//! the same names; flags are bare names, `name=false` clears one, and
//! `.shift` and `.coder` start from the reset value like `shift(..)` and
//! `coder(..)`:
//!
//! ```text
//! .out_count 1
//! .set_count 2
//! .jmp_irq 3
//! .wait_timeout
//! .shift autopull pull_threshold=8 tx_link=1
//! .coder tx rx nrzi stuff_len=6 bit_steps=4 crc_poly=0x8005
//! ; or, for a CRC of up to 32 bits (here CRC-32C):
//! .coder rx crc32 crc_poly32=0x1edc6f41
//! ```
//!
//! [`Listing::from_program`] prints a program with these directives, so that
//! its text assembles to the same program and settings.

mod asm_error;
mod assembler;
mod instr_parser;
mod listing;
mod number;
mod option;
mod setting_reader;
mod setting_writer;

pub use crate::isa::{MEMORY_WORDS, PAGE_WORDS};
pub use asm_error::AsmError;
pub use listing::Listing;
