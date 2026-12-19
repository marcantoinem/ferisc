//! Atmel/Microchip PDI, the two-wire programming and debug interface of
//! AVR XMEGA chips: the programmer clocks PDI_CLK (the RESET pin) without
//! pause, and PDI_DATA carries synchronous UART frames (a start bit, 8 data
//! bits least significant first, even parity, two stop bits) that the chip
//! samples on the rising clock edge. Instructions (LDS, STS, LDCS, STCS,
//! KEY, REPEAT...) are a byte each, followed by their operands.

use crate::prelude::*;

/// Programmer side, sending: one frame per word ([`frame`]); the side-set
/// pin is PDI_CLK, `half_steps` steps a phase (2 to 16), the OUT pin is
/// PDI_DATA, changing while the clock is low. The clock keeps running with
/// the data line high (idle) when the FIFO is empty, which keeps the PDI
/// of the target enabled.
#[program(side_set = 1, out_count = 1, shift(out_right = true, pull_threshold = 32), timing(steps = [half_steps]))]
pub fn programmer(half_steps: u8) {
    assert!((2..=16).contains(&half_steps), "pdi::programmer: 2 to 16 steps a phase");
    // An empty FIFO gives 12 idle bits (all ones) to `pull noblock`.
    #[side(1)]
    x = !null;
    pull().noblock().side(1);
    loop {
        // Bits 0 to 10: the clock high phase of each is the loop jump,
        // the first one's this `set`.
        #[side(1)]
        y = 10;
        #[side(1)]
        #[delay(half_steps - 1)]
        for _ in 0..=y {
            shift_out(pins, 1).side(0).delay(half_steps - 1);
        }
        // Bit 11, then the next frame, read in the high phase: the clock
        // keeps the same period across frames.
        shift_out(pins, 1).side(0).delay(half_steps - 1);
        pull().noblock().side(1).delay(half_steps - 2);
    }
}

/// The 12-bit frame of `byte`, first bit at the bottom: start bit, data,
/// even parity, two stop bits.
pub fn frame(byte: u8) -> u32 {
    let parity = byte.count_ones() & 1;
    u32::from(byte) << 1 | parity << 9 | 0b11 << 10
}

/// Opcode of `KEY`, followed by the 8-byte key that enables NVM programming.
pub const KEY: u8 = 0xE0;
/// The NVM programming key, in the order it is sent.
pub const NVM_KEY: [u8; 8] = [0xFF, 0x88, 0xD8, 0xCD, 0x45, 0xAB, 0x89, 0x12];
/// `STCS` to control/status register `reg` (0 to 15), followed by a byte.
pub fn stcs(reg: u8) -> u8 {
    0xC0 | reg & 15
}
/// `STS` with a 4-byte address and a 1-byte value: opcode, then the address
/// least significant byte first, then the value.
pub fn sts(address: u32, value: u8) -> Vec<u8> {
    let mut v = vec![0x4C];
    v.extend(address.to_le_bytes());
    v.push(value);
    v
}
