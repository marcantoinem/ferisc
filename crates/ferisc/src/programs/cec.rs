//! HDMI CEC (consumer electronics control): one open-drain line shared by
//! the TV and its sources, 2.4 ms bits. A frame is a start bit (3.7 ms low,
//! 4.5 ms in all), then blocks of 10 bits: a byte (header: initiator and
//! destination addresses; then opcode and operands), EOM (1 on the last
//! block) and ACK. A 0 is low for 1.5 ms, a 1 for 0.6 ms; bits are read
//! 1.05 ms after their falling edge. The destination acknowledges a block
//! by holding the ACK bit low to 1.5 ms.

use crate::prelude::*;

/// Initiator (sender): the SET, OUT and IN pin is the CEC line (GPIO 0 to
/// 7, open drain with the bus pull-up). Steps of 50 us: `CLKDIV` 2999 at
/// 60 MHz. One word per block from [`block`], the first with a start bit;
/// one word comes back per block: its 10 bits as read on the line at
/// 1.05 ms, so a 0 in bit 0 (the ACK) means the destination acknowledged
/// it, and a differing bit means another initiator won the arbitration.
/// Blocks after the first start 0.2 ms late (bits of 2.6 ms, within the
/// 2.05 to 2.75 ms allowed). The host waits for the line to be free
/// before a frame. Before enabling, the host runs `set(pins, 0)` and
/// `set(pindirs, 0)`.
#[program(
    set_count = 1,
    out_count = 1,
    shift(autopush, in_right = false, out_right = false, push_threshold = 10),
    timing(steps = [9, 12, 16, 18, 21, 22, 74]),
)]
pub fn initiator() {
    loop {
        pull();
        shift_out(x, 1);
        if x != 0 {
            // Start bit: 3.7 ms low, 0.8 ms high.
            set(pindirs, 1).delay(31);
            nop().delay(31);
            nop().delay(9);
            set(pindirs, 0).delay(14);
        }
        y = 9;
        for _ in 0..=y {
            set(pindirs, 1).delay(11); // 0.6 ms low
            shift_out(pindirs, 1).delay(8); // released here for a 1
            shift_in(pins, 1).delay(8); // 1.05 ms: the bit on the line
            set(pindirs, 0).delay(16); // 1.5 ms: released
        }
    }
}

/// A word for [`initiator`]: a block with its byte, EOM if it is the last
/// one, the ACK bit (1, left to the destination), and the start bit before
/// it if it is the first. The bits are pin directions (a 1 keeps the line
/// low for a 0 bit).
pub const fn block(first: bool, byte: u8, last: bool) -> u32 {
    let bits = (byte as u32) << 2 | (last as u32) << 1 | 1;
    (first as u32) << 31 | (!bits & 0x3FF) << 21
}

/// The words of a message from `initiator` to `destination` (logical
/// addresses 0 to 15; 15 = broadcast): header, then `data` (opcode and
/// operands). A header alone is a polling message.
pub fn message(initiator: u8, destination: u8, data: &[u8]) -> Vec<u32> {
    let header = (initiator & 15) << 4 | (destination & 15);
    let bytes: Vec<u8> = std::iter::once(header).chain(data.iter().copied()).collect();
    let n = bytes.len();
    bytes.iter().enumerate().map(|(i, &b)| block(i == 0, b, i + 1 == n)).collect()
}

/// The byte, EOM and ACK of a word [`initiator`] returned (ACK true when
/// the line was low: acknowledged by a destination, or refused by a
/// broadcast follower).
pub const fn received(word: u32) -> (u8, bool, bool) {
    ((word >> 2) as u8, word >> 1 & 1 == 1, word & 1 == 0)
}
