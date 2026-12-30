//! Devices to connect to the pads that several test files share.

mod joybus_pad;
mod mdio_frame;
mod mdio_phy;
mod tap_state;

pub use joybus_pad::JoybusPad;
pub use mdio_frame::MdioFrame;
pub use mdio_phy::MdioPhy;
pub use tap_state::TapState;
