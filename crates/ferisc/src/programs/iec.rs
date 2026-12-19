//! Commodore serial IEC bus (VIC-20, C64, C128 and their disk drives and
//! printers): three open-collector lines, ATN, CLK and DATA, low when any
//! device pulls them ("true"). Bytes go least significant bit first, a bit
//! being valid on DATA (high for a 1) while CLK is released.
//!
//! A byte: the talker releases CLK (ready to send); every listener
//! releases DATA when ready for data; the talker pulls CLK and sends the 8
//! bits; a listener pulls DATA to accept the byte. Before the last byte
//! the talker waits over 200 us before pulling CLK, and the listener
//! answers by pulsing DATA (EOI). With ATN pulled by the controller, every
//! device listens: the bytes are commands (LISTEN, TALK, OPEN, CLOSE and
//! the secondary addresses).

use crate::prelude::*;

/// Controller as talker, the role of the computer: the chip drives the
/// lines through open-collector inverters (7406 or transistors, high =
/// line pulled), as the C64 does: OUT pin ATN, SET pins CLK then DATA; IN
/// pin the DATA line (high = released). A bit's DATA is set up for
/// `t_steps` steps (3 to 32) and valid for as long with CLK released: 60
/// us at `t_steps` 30 and `CLKDIV` 119 at 60 MHz.
///
/// One byte per word, from [`command`] (sent with ATN pulled) and
/// [`data`]: bit 0 pulls ATN for this byte, bit 1 asks for EOI (last byte
/// of a transfer), bits 2 to 9 are the byte, bit 10 keeps ATN pulled after
/// it (between the commands of one ATN sequence). The program waits for
/// the listeners (holding DATA, then releasing it, then accepting the
/// byte) without a time limit: a host that wants the 1 ms "device not
/// present" check times the transfer.
#[program(out_count = 1, set_count = 2, shift(out_right = true), timing(steps = [1, 2, t_steps, t_steps + 1, t_steps + 3], after_wait = [1, 2]))]
pub fn controller(t_steps: u8) {
    assert!((3..=32).contains(&t_steps), "iec::controller: phases of 3 to 32 steps");
    let t = t_steps;
    loop {
        pull();
        shift_out(pins, 1);
        shift_out(y, 1);
        // Hold CLK until a listener holds DATA.
        set(pins, 0b01);
        wait(pin(0) == 0);
        // Ready to send: release CLK, then wait for ready for data.
        set(pins, 0b00).delay(t - 1);
        wait(pin(0) == 1);
        if y != 0 {
            // EOI: no CLK for over 200 us; the listener pulses DATA.
            wait(pin(0) == 0);
            wait(pin(0) == 1);
        }
        set(pins, 0b01).delay(t - 1);
        y = 7;
        for _ in 0..=y {
            shift_out(x, 1);
            if x == 0 {
                // A 0: DATA pulled, then CLK released.
                set(pins, 0b11).delay(t - 1);
                set(pins, 0b10).delay(t - 1);
            } else {
                set(pins, 0b01).delay(t - 1);
                set(pins, 0b00).delay(t - 1);
            }
            set(pins, 0b01).delay(t - 3);
        }
        // A listener accepts the byte: DATA pulled.
        wait(pin(0) == 0);
        shift_out(pins, 1);
    }
}

/// A command byte for [`controller`], with ATN pulled; `more` keeps ATN
/// pulled after it, for the next command of the same sequence.
pub const fn command(byte: u8, more: bool) -> u32 {
    1 | (byte as u32) << 2 | (more as u32) << 10
}

/// A data byte for [`controller`]; `last` sends it with EOI.
pub const fn data(byte: u8, last: bool) -> u32 {
    (last as u32) << 1 | (byte as u32) << 2
}

/// The words for `bytes` sent as one transfer, EOI on the last.
pub fn transfer(bytes: &[u8]) -> Vec<u32> {
    bytes.iter().enumerate().map(|(i, &b)| data(b, i + 1 == bytes.len())).collect()
}

/// Command bytes.
pub const fn listen(device: u8) -> u8 {
    0x20 | (device & 0x1F)
}
pub const fn talk(device: u8) -> u8 {
    0x40 | (device & 0x1F)
}
pub const UNLISTEN: u8 = 0x3F;
pub const UNTALK: u8 = 0x5F;
/// Secondary address: data to channel `channel`.
pub const fn data_channel(channel: u8) -> u8 {
    0x60 | (channel & 0x0F)
}
pub const fn close(channel: u8) -> u8 {
    0xE0 | (channel & 0x0F)
}
pub const fn open(channel: u8) -> u8 {
    0xF0 | (channel & 0x0F)
}
