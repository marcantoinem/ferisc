//! How bits stand on a line: what the decoders read and the senders write.

mod line_code;
mod parity;
mod word_order;

pub use line_code::LineCode;
pub use parity::Parity;
pub use word_order::WordOrder;
