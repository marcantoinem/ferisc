//! Levels of the pair of a low-speed link: bit 0 is D-, bit 1 D+.

/// Idle: D- high, D+ low.
pub const J: u8 = 0b01;
pub const K: u8 = 0b10;
/// Both low: the end of a packet.
pub const SE0: u8 = 0b00;
