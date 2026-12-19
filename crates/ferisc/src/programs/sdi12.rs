//! SDI-12: the one-wire bus of environmental sensors (soil moisture,
//! weather stations, water level). 1,200 baud, 7 data bits, even parity,
//! one stop bit, inverted logic (a 1 is low, the line idles low). The data
//! recorder wakes the sensors with a break (12 ms or more high) and 8.33
//! ms of marking (low), sends a command ("0M!"), releases the line, and
//! the sensor answers ("00011\r\n").

use crate::prelude::*;

/// Data recorder: the SET, OUT and IN pin is the data line (GPIO 0 to 7,
/// so that it can be released). `steps_per_bit` steps per bit (2 to 33): 8
/// at `CLKDIV` 6249 is 1,200 baud at 60 MHz. Each word is a frame from
/// [`char`] or [`BREAK`]: the line levels of its bits, so any frame length
/// works, and a flag that releases the line after it (the last character
/// of a command), for the sensor's answer. The host waits the marking time
/// after a break before the command. Before enabling, the host runs
/// `set(pins, 0)`.
#[program(out_count = 1, set_count = 1, timing(steps = [1, 2, steps_per_bit, steps_per_bit + 1]))]
pub fn tx(steps_per_bit: u8) {
    assert!((3..=33).contains(&steps_per_bit), "sdi12::tx: 3 to 33 steps per bit");
    let hold = steps_per_bit - 2;
    loop {
        pull();
        set(pindirs, 1);
        // Start bit (high): this instruction, its delay and the length.
        set(pins, 1).delay(hold);
        shift_out(x, 5);
        for _ in 0..=x {
            shift_out(pins, 1).delay(hold);
        }
        // Stop bit (low), then the line released if the flag is set.
        set(pins, 0).delay(hold - 1);
        shift_out(y, 1);
        if y != 0 {
            set(pindirs, 0);
        }
    }
}

/// Receiver of the sensor's answer: the IN pin (the data line, also the
/// `jmp_pin`), `steps_per_bit` steps per bit (even, 4 to 22). One word per
/// character, the 8 bits (7 data bits then parity) at the top: [`decode`]
/// checks the parity. A stop bit that is not low raises IRQ
/// `framing_error_irq`, as the break does. It also reads the recorder's
/// own command go by.
#[program(shift(in_right = true), timing(steps = [steps_per_bit, 3 * steps_per_bit / 2], after_wait = [3 * steps_per_bit / 2]))]
pub fn rx(steps_per_bit: u8, framing_error_irq: u8) {
    assert!(
        steps_per_bit.is_multiple_of(2) && (4..=22).contains(&steps_per_bit),
        "sdi12::rx: even, 4 to 22 steps per bit"
    );
    loop {
        wait(pin(0) == 1);
        #[delay(steps_per_bit + steps_per_bit / 2 - 2)]
        x = 7;
        #[delay(steps_per_bit - 3)]
        for _ in 0..=x {
            y = !pins;
            shift_in(y, 1);
        }
        if jmp_pin() {
            irq_set(framing_error_irq);
            wait(pin(0) == 0);
        } else {
            push();
        }
    }
}

/// A word for [`tx`]: the length, then `bits` line levels (1 to 26) from
/// bit 5, then the release flag.
const fn frame(levels: u32, bits: u8, release: bool) -> u32 {
    (bits as u32 - 1) | levels << 5 | (release as u32) << (5 + bits)
}

/// A word for [`tx`]: the break, 14 bits high after the start bit (12.5
/// ms at 1,200 baud), then the stop bit.
pub const BREAK: u32 = frame(0x3FFF, 14, false);

/// A word for [`tx`]: character `c` (7 bits, even parity, inverted), with
/// the line released after it if `last`.
pub const fn char(c: u8, last: bool) -> u32 {
    let data = (c & 0x7F) as u32;
    let bits = data | (data.count_ones() & 1) << 7;
    frame(!bits & 0xFF, 8, last)
}

/// The words of a command, the line released after its last character.
pub fn command(text: &str) -> Vec<u32> {
    let n = text.len();
    text.bytes().enumerate().map(|(i, c)| char(c, i + 1 == n)).collect()
}

/// The character of a word from [`rx`], `None` on a parity error.
pub const fn decode(word: u32) -> Option<u8> {
    let bits = word >> 24;
    if bits.count_ones() & 1 == 0 { Some((bits & 0x7F) as u8) } else { None }
}
