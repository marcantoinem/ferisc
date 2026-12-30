//! When a stuff bit is due.

/// What run of data makes the sender insert a bit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StuffRule {
    /// A bit of the opposite level after this many equal levels (CAN: 5).
    Equal(usize),
    /// A zero after this many ones (USB: 6, HDLC: 5).
    Ones(usize),
}
