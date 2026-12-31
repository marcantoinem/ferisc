//! The instruction set and the program builder of ferisc. Use them through the
//! `ferisc` crate; they live here so that `ferisc-macros` can build programs at
//! compile time with the same code.
//!
//! A [`Builder`] turns instructions, each [`Emitted`](builder::Emitted) with
//! its options, and jumps to a [`Label`] into a [`Program`]; a [`ClockDivider`]
//! sets the rate it runs at.
//!
//! # Examples
//!
//! ```
//! use ferisc_core::isa::{Cond, SetDest};
//! use ferisc_core::{Builder, ClockDivider};
//!
//! let mut builder = Builder::new(0);
//! let top = builder.here();
//! builder.set(SetDest::Pins, 1).delay(9);
//! builder.set(SetDest::Pins, 0).delay(8);
//! builder.jmp(Cond::Always, top);
//! let square = builder.finish().unwrap();
//! assert_eq!(square.len(), 3);
//!
//! // 20 steps a period: 1 MHz from 20 million steps a second.
//! let divider = ClockDivider::from_rates(60_000_000, 20_000_000).unwrap();
//! assert_eq!(divider.to_clkdiv(), 2);
//! ```

pub mod builder;
mod clock_divider;
pub mod config;
pub mod isa;
mod program;
pub mod timing;

pub use builder::{BuildError, Builder, Fragment, Label, Value};
pub use clock_divider::ClockDivider;
pub use program::Program;
