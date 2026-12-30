//! Devices on the board around the chip.
//!
//! Some only send: each turns a message into waves for one or more pads,
//! played over the pads' own setup, and what the chip answers shows on its
//! pins and in the decoders. Others answer: models that watch the pads every
//! cycle and drive them back, as a real part would.

mod device_params;
mod device_player;
mod eeprom_responder;
mod level_sender;
mod line_sender;
mod nec_sender;
mod pad_wave;
mod ps2_sender;
mod responder;
mod responder_runner;
mod responder_selector;
mod sender;
mod sender_selector;
mod uart_sender;

pub use device_player::DevicePlayer;
pub use responder::{Responder, ResponderState};
pub use responder_runner::ResponderRunner;
pub use responder_selector::ResponderSelector;
#[cfg(test)]
pub use sender_selector::SenderSelector;
