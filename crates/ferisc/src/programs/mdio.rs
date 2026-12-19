//! MDIO (IEEE 802.3 clause 22 and 45): the management bus of Ethernet
//! PHYs. MDC is a clock from the controller (up to 2.5 MHz); MDIO is a
//! shared data line with a pull-up. A frame is 32 ones (preamble), then 32
//! bits most significant first: start, opcode, PHY (port) address,
//! register (device) address, turnaround, 16 data bits.

use crate::prelude::*;

/// Controller (station management): MDIO is the OUT, SET and IN pin
/// (GPIO 0 to 7, with the bus pull-up), MDC the side-set pin. MDIO is
/// driven open drain: low, or released. A half period of MDC is
/// `half_steps` steps (2 to 16): 12 steps at 60 MHz is 2.5 MHz.
///
/// One word per frame, from [`read`], [`write`] or the clause 45 helpers;
/// the program sends the preamble itself. Every frame pushes one word: the
/// line as read on each rising edge of MDC, so the low 16 bits of a read
/// frame are the register ([`result`]); the host reads (or drops) one word
/// per frame. MDIO changes when MDC falls and is read as MDC rises, 2
/// system clocks after the PHY drove it at the earlier rising edge at
/// least half a period before, which covers the PHY's 300 ns output delay
/// from 2 steps of half a period at 60 MHz with `half_steps` 12.
#[program(
    side_set = 1,
    out_count = 1,
    set_count = 1,
    shift(autopush, in_right = false, out_right = false, push_threshold = 32),
    timing(steps = [half_steps, half_steps + 1, half_steps + 3]),
)]
pub fn controller(half_steps: u8) {
    assert!((2..=16).contains(&half_steps), "mdio::controller: half periods of 2 to 16 steps");
    let h = half_steps;
    set(pins, 0).side(0);
    loop {
        set(pindirs, 0).side(0);
        pull().side(0);
        #[side(0)]
        x = 31;
        #[side(1)]
        for _ in 0..=x {
            nop().side(0).delay(h - 1);
            nop().side(1).delay(h - 2);
        }
        #[side(1)]
        x = 31;
        #[side(1)]
        for _ in 0..=x {
            shift_out(pindirs, 1).side(0).delay(h - 1);
            shift_in(pins, 1).side(1).delay(h - 2);
        }
    }
}

/// A frame: the bits after the preamble, inverted for the open-drain
/// output (a 1 releases the line).
const fn frame(bits: u32) -> u32 {
    !bits
}

/// Clause 22 read of register `reg` (0 to 31) of PHY `phy` (0 to 31): the
/// turnaround and data bits release the line for the PHY.
pub const fn read(phy: u8, reg: u8) -> u32 {
    frame(0b0110 << 28 | (phy as u32 & 31) << 23 | (reg as u32 & 31) << 18 | 0x3FFFF)
}

/// Clause 22 write of `value` to register `reg` of PHY `phy`.
pub const fn write(phy: u8, reg: u8, value: u16) -> u32 {
    frame(0b0101 << 28 | (phy as u32 & 31) << 23 | (reg as u32 & 31) << 18 | 0b10 << 16 | value as u32)
}

/// The register a read frame returned, `None` when no PHY drove the
/// second turnaround bit low (no PHY at that address).
pub const fn result(word: u32) -> Option<u16> {
    if word >> 16 & 1 == 0 { Some(word as u16) } else { None }
}

/// Clause 45 frame: start 00, then `op`, port `prtad`, device `devad`.
const fn c45(op: u32, prtad: u8, devad: u8, low18: u32) -> u32 {
    frame(op << 28 | (prtad as u32 & 31) << 23 | (devad as u32 & 31) << 18 | low18)
}

/// Clause 45: sets the register address of device `devad` of port `prtad`.
pub const fn c45_address(prtad: u8, devad: u8, address: u16) -> u32 {
    c45(0b00, prtad, devad, 0b10 << 16 | address as u32)
}

/// Clause 45: writes the addressed register.
pub const fn c45_write(prtad: u8, devad: u8, value: u16) -> u32 {
    c45(0b01, prtad, devad, 0b10 << 16 | value as u32)
}

/// Clause 45: reads the addressed register ([`result`]).
pub const fn c45_read(prtad: u8, devad: u8) -> u32 {
    c45(0b11, prtad, devad, 0x3FFFF)
}

/// Clause 45: reads the addressed register, then moves the address on.
pub const fn c45_read_increment(prtad: u8, devad: u8) -> u32 {
    c45(0b10, prtad, devad, 0x3FFFF)
}
