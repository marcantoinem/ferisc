//! A board: the chip, its host, the programs of the four state machines and
//! the pads around it; loaded from a setup as the tests load it, and driven
//! by the host console's commands.

#[allow(clippy::module_inception)] // `Board` is what the module is about
mod board;
mod board_loader;
mod console_answer;
mod console_line;
mod console_runner;
mod machine_setup;

pub use board::Board;
pub use board_loader::BoardLoader;
pub use console_runner::ConsoleRunner;
pub use machine_setup::MachineSetup;
