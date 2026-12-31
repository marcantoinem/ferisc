//! Static timing of a program: the number of steps between its events, on every
//! path through the code.
//!
//! An event is an instruction that writes output pins or pin directions (`out`,
//! `set` and `mov` to `pins` or `pindirs`), changes the side-set value, or
//! samples the input pins (`in pins`, `mov` from `pins`, `jmp pin`). It happens
//! at the step its instruction starts. A `wait` depends on the outside world,
//! so intervals are measured from the step it completes, never across it. FIFO
//! operations are taken not to stall, and both branches of a `jmp` to be
//! possible.
//!
//! [`Timing::from_program`] walks every path from each event and each `wait` on
//! a loop to the next event; code that runs once at the start is not measured.
//! A [`Contract`] constrains the step counts found. A loop with no event in it
//! (a delay loop counted by X or Y) makes the timing depend on data; a jump
//! through `pc` makes it unknown.

mod contract;
mod flow;
mod found;
mod violation;
mod walker;

pub use contract::Contract;
pub use flow::FlowStep;
pub use found::Timing;
pub use violation::{Refusal, Violation};
