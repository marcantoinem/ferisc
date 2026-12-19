//! HD44780 character LCDs (16x2, 20x4 and the many compatible
//! controllers) on their 4-bit parallel bus, write only (R/W tied low): the
//! program waits out each command's execution time instead of reading the
//! busy flag.

use crate::prelude::*;

/// Writer: the OUT pins are D4, D5, D6, D7 then RS (5 GPIOs in a row), the
/// side-set pin is E. Steps of [`STEP_NS`] (`CLKDIV` 14 at 60 MHz): E is
/// high for 2 steps (500 ns) with data set up 2 steps before and held
/// until the next nibble. Each word is two nibble writes, each followed by
/// a wait of a number of units of 17 steps (4.25 us): [`command`],
/// [`data`] and [`init`] build them.
#[program(side_set = 1, out_count = 5, shift(autopull, pull_threshold = 32), timing(steps = [2, 19], data_dependent))]
pub fn write() {
    loop {
        shift_out(pins, 5).side(0).delay(1);
        nop().side(1).delay(1);
        nop().side(0);
        shift_out(x, 11).side(0);
        #[side(0)]
        for _ in 0..=x {
            nop().side(0).delay(15);
        }
    }
}

/// The step the timing of [`write`] and the helpers assume, in ns.
pub const STEP_NS: u32 = 250;

/// Execution time of most commands and of data writes, in us.
pub const SHORT_US: u32 = 37;

/// Execution time of clear display and return home, in us.
pub const LONG_US: u32 = 1520;

/// Wait units of 17 steps after a nibble, for `us` microseconds.
const fn units(us: u32) -> u32 {
    let unit_ns = 17 * STEP_NS;
    let n = (us * 1000).div_ceil(unit_ns);
    if n == 0 { 0 } else { n - 1 }
}

/// One nibble write: RS, the nibble, the wait after it.
const fn nibble(rs: bool, n: u8, wait_us: u32) -> u32 {
    (n as u32 & 15) | (rs as u32) << 4 | units(wait_us) << 5
}

/// A byte as two nibbles, high first, then `wait_us`.
const fn byte(rs: bool, b: u8, wait_us: u32) -> u32 {
    nibble(rs, b >> 4, 0) | nibble(rs, b & 15, wait_us) << 16
}

/// A command (RS low), with the wait it needs.
pub const fn command(c: u8) -> u32 {
    byte(false, c, if c == 0x01 || c & 0xFE == 0x02 { LONG_US } else { SHORT_US })
}

/// A character for the display RAM (RS high).
pub const fn data(c: u8) -> u32 {
    byte(true, c, SHORT_US)
}

/// Initialisation by instruction into 4-bit mode (from any state, 40 ms
/// after power on), then 2 lines 5x8, display on without cursor,
/// increment, clear.
pub fn init() -> Vec<u32> {
    vec![
        nibble(false, 3, 4100) | nibble(false, 3, 100) << 16,
        nibble(false, 3, 100) | nibble(false, 2, 100) << 16,
        command(0x28),
        command(0x0C),
        command(0x06),
        command(0x01),
    ]
}

/// Moves the cursor to `col` of `row` (0 to 3, rows of a 20x4 display).
pub const fn cursor(row: u8, col: u8) -> u32 {
    let base = [0x00, 0x40, 0x14, 0x54][row as usize & 3];
    command(0x80 | (base + col))
}

/// The words that write `text` (one byte per character).
pub fn text(text: &str) -> Vec<u32> {
    text.bytes().map(data).collect()
}
