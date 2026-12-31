//! A spare copy of a program: two state machines run it in the same clock
//! cycles and drive the same pins, so either one can stop at any moment and the
//! pins do not show it (docs/spare-copy.md).
//!
//! It relies on three things the chip does:
//! - one write to `CTRL` restarts and enables several state machines at once,
//!   which aligns their clock dividers;
//! - two state machines that write the same value to a pin in the same cycle
//!   give that value, and a stopped one writes nothing;
//! - a FIFO link gives a word to two TX FIFOs in the same cycle.

mod copies;
mod feeder;
mod pair;
mod spare_error;

pub use pair::Pair;
pub use spare_error::SpareError;
