//! unio: Microchip UNI/O EEPROM read (see TASKS.md).
//!
//! SCIO is GPIO 0, open drain: the output value stays 0 and the program
//! drives the line with its direction (1 = pulled low, 0 = released).
//!
//! The program is a "cell" engine. One cell is one Manchester bit period of
//! 8 steps (2.5 us each, 20 us a bit). In every cell it writes two half-bit
//! directions taken from the TX FIFO (first half, second half) and samples
//! the line at 1/4 and 3/4 of the bit. The host builds the whole waveform of
//! a read (0x55 header, MAK bits, released SAK and data cells) in
//! [`read`], so the slave's bits are released cells, and [`bytes`] decodes
//! the samples. Before the cells come the standby pulse (line released for
//! 770 us) and the start header (line low for 7.5 us).
//!
//! TX words of one read: `cells - 1`, then the cells, 16 per word, two bits
//! each, least significant first (bit 2k = first half of cell k, 2k + 1 =
//! second half). The cell count is padded to a multiple of 16 with
//! released cells, so every word is used up. RX: one word per 16 cells, the
//! samples in the same bit positions.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// 2.5 us steps: 150 system clocks.
pub const CLKDIV: u32 = 149;

/// SET, OUT and IN on GPIO 0.
pub fn pins() -> Pins {
    Pins {
        out_base: 0,
        set_base: 0,
        side_base: 0,
        in_base: 0,
        jmp_pin: 0,
    }
}

#[program(
    set_count = 1,
    out_count = 1,
    shift(autopull, autopush, in_right, out_right),
    timing(steps = [2, 3, 15], data_dependent)
)]
pub fn unio_cells() {
    loop {
        shift_out(x, 32); // cells - 1 (autopull: OSR is always used up here)
        // Standby pulse: the line released, 28 x 11 = 308 steps = 770 us.
        y = 27;
        for _ in 0..=y {
            nop().delay(9);
        }
        set(pindirs, 1).delay(2); // start header: low for 3 steps, 7.5 us
        for _ in 0..=x {
            shift_out(pindirs, 1).delay(1); // first half
            shift_in(pins, 1).delay(1); // sample at 1/4
            shift_out(pindirs, 1).delay(1); // second half
            shift_in(pins, 1); // sample at 3/4, then jmp x--: 8 steps a cell
        }
    }
}

/// The program, built.
pub fn program() -> Program {
    unio_cells()
}

/// Output value 0 on SCIO, line released.
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}

/// What a cell does.
#[derive(Clone, Copy, PartialEq)]
enum Cell {
    /// The master sends a Manchester bit.
    Bit(bool),
    /// Released: the slave sends (or nobody does).
    Free,
}

impl Cell {
    /// Two direction bits: first half in bit 0, second in bit 1.
    fn dirs(self) -> u32 {
        match self {
            // 1: low then high: pulled, released.
            Cell::Bit(true) => 0b01,
            // 0: high then low: released, pulled.
            Cell::Bit(false) => 0b10,
            Cell::Free => 0b00,
        }
    }
}

/// One byte the master sends, its MAK and a released SAK cell.
fn send(out: &mut Vec<Cell>, value: u8, mak: bool) {
    for i in (0..8).rev() {
        out.push(Cell::Bit(value >> i & 1 != 0));
    }
    out.push(Cell::Bit(mak));
    out.push(Cell::Free); // SAK (NoSAK after the header)
}

/// Cells of a read of `count` bytes; the layout [`bytes`] expects.
fn cells(address: u16, count: u8) -> Vec<Cell> {
    let mut out = Vec::new();
    send(&mut out, 0x55, true);
    send(&mut out, 0xA0, true);
    send(&mut out, 0x03, true);
    send(&mut out, (address >> 8) as u8, true);
    send(&mut out, address as u8, true);
    for i in 0..count {
        for _ in 0..8 {
            out.push(Cell::Free);
        }
        out.push(Cell::Bit(i + 1 < count));
        out.push(Cell::Free);
    }
    while out.len() % 16 != 0 {
        out.push(Cell::Free);
    }
    out
}

/// The words of one read of `count` bytes (1 to 16) from `address`.
pub fn read(address: u16, count: u8) -> Vec<u32> {
    let count = count.clamp(1, 16);
    let cells = cells(address, count);
    let mut words = vec![cells.len() as u32 - 1];
    for chunk in cells.chunks(16) {
        let mut word = 0;
        for (k, cell) in chunk.iter().enumerate() {
            word |= cell.dirs() << (2 * k);
        }
        words.push(word);
    }
    words
}

/// The (first, second) half samples of cell `k`.
fn sample(rx: &[u32], k: usize) -> Option<(bool, bool)> {
    let word = *rx.get(k / 16)?;
    let shift = 2 * (k % 16);
    Some((word >> shift & 1 != 0, word >> (shift + 1) & 1 != 0))
}

/// A SAK: the slave sends a 1, low then high.
fn sak(rx: &[u32], k: usize) -> bool {
    sample(rx, k) == Some((false, true))
}

/// The bytes of one read, or `None` if a SAK was missing.
pub fn bytes(rx: &[u32]) -> Option<Vec<u8>> {
    // The header (cells 0 to 9) ends with NoSAK; the four command bytes end
    // with SAKs at cells 19, 29, 39 and 49.
    for k in [19, 29, 39, 49] {
        if !sak(rx, k) {
            return None;
        }
    }
    let mut data = Vec::new();
    let mut k = 50;
    loop {
        let mut value = 0u8;
        for i in 0..8 {
            // A data bit is the level of its second half.
            let (_, second) = sample(rx, k + i)?;
            value = value << 1 | second as u8;
        }
        data.push(value);
        if !sak(rx, k + 9) {
            return None;
        }
        // The master's MAK read back: 1 is low then high, 0 ends the read.
        let (_, mak) = sample(rx, k + 8)?;
        if !mak || data.len() >= 16 {
            break;
        }
        k += 10;
    }
    Some(data)
}
