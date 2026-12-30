//! The board's part of a state machine's configuration.

use ferisc::config::Pins;

/// What the board decides for one state machine: where its pin groups sit
/// and its clock divider. Everything else comes with the program.
#[derive(Debug, Clone, Copy, Default)]
pub struct SmSetup {
    /// The integer part of the `CLKDIV` register.
    pub clkdiv: u16,
    pub pins: Pins,
}
