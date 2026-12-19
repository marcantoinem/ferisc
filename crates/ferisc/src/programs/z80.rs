//! Zilog Z80 bus cycles: the chip on the CPU side of a Z80 bus, one machine
//! cycle at a time (opcode fetch, memory read and write, I/O read and
//! write), to drive Z80 peripherals and memories or to test them. The
//! host decides the cycles, the bus answers the reads.

use crate::prelude::*;

/// Bus master: D0 to D7 are GPIO 0 to 7 (OUT and IN pins), then /M1, /RD,
/// /WR, /MREQ and /IORQ on the next five GPIOs (OUT pins 8 to 12, which
/// are also the five SET pins). One machine cycle per word ([`cycle`]):
/// the program puts the active control lines and the data on the bus,
/// drives D0 to D7 for a write, holds the cycle for `steps` steps (2 to
/// 32), takes the byte on D0 to D7 at its end (one word back per cycle:
/// the byte read, or the byte written), then raises every control line
/// and releases D0 to D7 for `steps` steps. Before enabling, the host runs
/// `set(pins, 31)` so the control lines start inactive.
#[program(out_count = 13, set_count = 5, shift(out_right = true, in_right = false, push_threshold = 8), timing(steps = [1, 2, steps - 1]))]
pub fn bus(steps: u8) {
    assert!((2..=32).contains(&steps), "z80::bus: 2 to 32 steps a phase");
    loop {
        pull();
        shift_out(pins, 13);
        shift_out(pindirs, 8).delay(steps - 2);
        shift_in(pins, 8);
        push();
        set(pins, 31);
        shift_out(pindirs, 8).delay(steps - 3);
    }
}

/// A machine cycle for [`bus`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cycle {
    /// Opcode fetch (M1): /M1, /MREQ and /RD low.
    Fetch,
    /// Memory read: /MREQ and /RD low.
    MemRead,
    /// Memory write of a byte: /MREQ and /WR low, D0 to D7 driven.
    MemWrite(u8),
    /// I/O read: /IORQ and /RD low.
    IoRead,
    /// I/O write of a byte: /IORQ and /WR low, D0 to D7 driven.
    IoWrite(u8),
}

/// The [`bus`] word for one cycle: data in bits 0 to 7, the five control
/// levels (/M1, /RD, /WR, /MREQ, /IORQ) in bits 8 to 12, the direction of
/// D0 to D7 in bits 13 to 20 (all ones for a write).
pub const fn cycle(c: Cycle) -> u32 {
    // Active-low levels, /M1 first.
    let (control, data, write): (u32, u8, bool) = match c {
        Cycle::Fetch => (0b10100, 0, false),
        Cycle::MemRead => (0b10101, 0, false),
        Cycle::MemWrite(d) => (0b10011, d, true),
        Cycle::IoRead => (0b01101, 0, false),
        Cycle::IoWrite(d) => (0b01011, d, true),
    };
    data as u32 | control << 8 | if write { 0xFF << 13 } else { 0 }
}
