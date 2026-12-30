//! The devices that only send.

use super::pad_wave::PadWave;

/// Sends a message to the chip.
pub trait Sender {
    /// The waves of the message, one for each pad it plays on, all from the
    /// same cycle.
    fn send(&self) -> Vec<PadWave>;
}
