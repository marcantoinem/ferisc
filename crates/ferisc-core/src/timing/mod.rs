//! Static timing of a program: the number of steps between the events a
//! protocol's timing is made of, on every path through the code.
//!
//! An event is an instruction that writes output pins or pin directions
//! (`out`, `set` and `mov` to `pins` or `pindirs`), that changes the side-set
//! value, or that samples the input pins (`in pins`, `mov` from `pins`,
//! `jmp pin`). It happens at the step its instruction starts. A `wait`
//! is a synchronisation point: its own timing depends on the outside world,
//! so the analysis measures from the step it completes, never across it.
//! FIFO operations are taken not to stall (the host keeps up), and every
//! branch of a `jmp` is taken to be possible.
//!
//! [`Timing::from_program`] walks every path from every event and every
//! `wait` on a loop (code that runs once at the start only sets up) to the
//! next event: the set of step counts it finds is what a protocol's timing
//! [`Contract`] constrains. A loop with no event in it (a delay loop counted
//! by X or Y) makes the timing depend on data; a jump through `pc` makes it
//! unknown.

mod contract;
mod flow;
mod found;
mod violation;
mod walker;

pub use contract::Contract;
pub use flow::FlowStep;
pub use found::Timing;
pub use violation::{Refusal, Violation};
