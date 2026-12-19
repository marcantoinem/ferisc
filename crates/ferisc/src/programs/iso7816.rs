//! ISO/IEC 7816-3 smart cards, protocol T=0: the reader side of the I/O
//! line, half duplex, with the character-level error signalling of T=0.
//!
//! A character is a start bit, 8 data bits (direct convention: least
//! significant first, high is 1), an even parity bit and a guard time: 12
//! elementary time units (etu) from start bit to start bit. An etu is
//! F / D cycles of the card's clock, 372 at the default rates (F = 372,
//! D = 1), so the reader runs from the same 60 MHz as the card's CLK:
//! with CLK from [`clock::square`](super::clock::square) at 60 MHz / `c`
//! and `steps` steps per etu, `CLKDIV` is 372 × `c` / `steps` − 1. For
//! CLK at 3.75 MHz (`c` = 16) and 31 steps per etu, `CLKDIV` 191:
//! 10,081 baud exactly. A receiver that finds a parity error holds the
//! line low from 10.5 etu for 1 etu; the transmitter sees it at 11 etu and
//! sends the character again.
//!
//! The inverse convention (low is 1, most significant bit first) and the
//! answer to reset are the host's: the reset and power pins are GPIOs it
//! sets through `EXEC` or another program.

use crate::prelude::*;

/// Parity as a 1-bit CRC (`x + 1`): the line coder sums the bits.
const PARITY: u16 = 0x8000;

/// The reader's I/O, `steps` steps per etu (8 to 32): OUT, SET, IN and
/// `jmp_pin` are the I/O line, on GPIO 0 to 7 (it needs a direction) with
/// the card's pull-up. One host word per character:
///
/// - [`send`]`(byte)`: the program sends the character (start, data,
///   parity from the line coder), releases the line for the guard time and
///   checks it at 11 etu; if the card signals an error, it sends the
///   character again 2 etu after the line is back high, until the card
///   takes it. The next character starts 12 etu after this one.
/// - [`RECEIVE`]: the program waits for the card's next character (for as
///   long as it takes), samples it in the middle of each etu, and pushes a
///   word that [`received`] reads. On a parity error it holds the line low
///   from 10.5 to 11.5 etu, so the card sends the character again: the
///   host queues another [`RECEIVE`] for it.
///
/// T=0 leaves 16 etu between the start bits of two characters that go in
/// opposite directions: before a [`send`] that follows a received
/// character, the host waits at least 6 etu after reading it.
#[program(
    out_count = 1,
    set_count = 1,
    shift(out_right = true, in_right = true),
    coder(tx, rx, bit_steps = steps, crc_poly = PARITY),
    timing(steps = [1, 2, 3, 4, 6, 8, 11, steps, steps / 2 + 1, 2 * steps + 2], after_wait = [steps / 2 + 1, 2 * steps + 2]),
)]
pub fn reader(steps: u8) {
    assert!((8..=32).contains(&steps), "iso7816::reader: 8 to 32 steps per etu");
    'char: loop {
        pull();
        crc = null; // also left at 0 by a character sent: its parity
        x = osr;
        if x != 0 {
            // Send.
            y = osr; // kept for a repetition
            loop {
                set(pins, 1); // at least an etu after the last line operation
                set(pindirs, 1);
                x = 8;
                for _ in 0..=x {
                    shift_out(pins, 1); // start bit and data
                }
                osr = crc;
                shift_out(pins, 1); // parity
                set(pins, 1); // 10 etu: guard time
                set(pindirs, 0);
                set(pins, 1); // 11 etu: the card's error signal, if any
                if jmp_pin() {
                    continue 'char;
                }
                wait(pin(0) == 1).delay(steps - 1);
                nop().delay(steps - 1);
                osr = y;
            }
        }
        // Receive: after the parity bit of a character just received, to
        // the middle of the next start bit, then 10 bits a whole etu apart
        // (the first line operation after a pause runs at once).
        wait(pin(0) == 1);
        wait(pin(0) == 0).delay(steps / 2 - 1);
        x = 9;
        for _ in 0..=x {
            shift_in(pins, 1);
        }
        x = crc; // 1 on a parity error
        if x != 0 {
            set(pins, 0); // 10.5 etu, not driven yet
            set(pindirs, 1).delay(steps - 1); // low for an etu
            set(pindirs, 0);
        }
        shift_in(x, 1);
        push();
    }
}

/// The host word that receives a character.
pub const RECEIVE: u32 = 0;

/// The host word that sends `byte`.
pub const fn send(byte: u8) -> u32 {
    (byte as u32) << 1 | 1 << 9
}

/// A character with a parity error, that the reader signalled: the card
/// sends it again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParityError(pub u8);

/// The byte of a word pushed by [`reader`] after a [`RECEIVE`].
pub fn received(word: u32) -> Result<u8, ParityError> {
    let byte = (word >> 22) as u8;
    if word >> 31 == 1 { Err(ParityError(byte)) } else { Ok(byte) }
}
