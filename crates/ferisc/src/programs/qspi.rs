//! Quad SPI flash reads (W25Q, MX25, IS25 and the like): the Fast Read
//! Quad Output command (0x6B) sends the command and a 24-bit address on
//! IO0, waits 8 dummy clocks, then reads 4 bits per clock on IO0 to IO3.

use crate::prelude::*;

/// Side-set values: bit 0 is SCK, bit 1 is CS (high = deselected).
const IDLE: u8 = 0b10;
const LOW: u8 = 0b00;
const HIGH: u8 = 0b01;

/// Reader: the OUT, SET and IN pins are IO0 to IO3 (4 GPIOs in a row, 0 to
/// 7 to turn around), side-set is SCK then CS. A command bit takes 2
/// steps (SCK low, then high as the flash reads it); a data nibble 3 (SCK
/// high, the nibble read, SCK low as the flash puts the next one out). The
/// nibble is read 2 steps after the flash drove it, which must cover its
/// output delay and the 2 system clocks of the input synchroniser:
/// `CLKDIV` 1 or more at 60 MHz (SCK up to 10 MHz).
///
/// The host queues two words per read: [`read`] (command and address) and
/// the number of 32-bit words to read minus one; the words come back with
/// the first byte at the top. IO2 and IO3 (/WP, /HOLD) must have pull-ups,
/// or the flash be set to quad mode, as usual for this command.
#[program(
    side_set = 2,
    out_count = 1,
    set_count = 4,
    shift(autopush, in_right = false, out_right = false, push_threshold = 32),
    timing(steps = [1, 2, 3]),
)]
pub fn read() {
    loop {
        pull().side(IDLE);
        set(pindirs, 0b0001).side(IDLE);
        #[side(LOW)]
        x = 31;
        #[side(HIGH)]
        for _ in 0..=x {
            shift_out(pins, 1).side(LOW);
        }
        // 8 dummy clocks; IO0 released.
        set(pindirs, 0).side(LOW);
        #[side(LOW)]
        x = 7;
        #[side(HIGH)]
        for _ in 0..=x {
            nop().side(LOW);
        }
        pull().side(LOW);
        #[side(LOW)]
        x = osr;
        // Words of 8 nibbles, each read one step after SCK rises.
        #[side(LOW)]
        for _ in 0..=x {
            #[side(LOW)]
            y = 7;
            #[side(LOW)]
            for _ in 0..=y {
                nop().side(HIGH);
                shift_in(pins, 4).side(HIGH);
            }
        }
    }
}

/// The first word of a read at `address`: command 0x6B and the address.
pub const fn read_command(address: u32) -> u32 {
    0x6B << 24 | (address & 0xFF_FFFF)
}
