//! Reference model of the line coder (docs/line-coder.md), written the way
//! the protocol documents describe it and independent of the hardware's
//! structure.

mod bit_order;
mod can_frame;
mod crc;
mod line_code;
mod line_state;
mod manchester_code;
mod stuff_rule;

pub use bit_order::BitOrder;
pub use can_frame::CanFrame;
pub use crc::Crc;
pub use line_code::LineCode;
pub use manchester_code::ManchesterCode;
pub use stuff_rule::StuffRule;
