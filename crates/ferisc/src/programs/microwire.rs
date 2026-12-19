//! Microwire serial EEPROMs (93C46, 93C56, 93C66 in 16-bit organisation):
//! a start bit, a 2-bit opcode and the address, then the data; chip select
//! is active high. Frames for `spi::master_mode(0, ...)` with the address
//! width of the part (6 bits for the 93C46), or for [`master`], which also
//! drives chip select.

use crate::prelude::*;

/// Master with its own chip select: side-set is SK (first side-set pin)
/// then CS (second, active high), DI (to the part) is the OUT pin, DO the
/// IN pin. One frame per word ([`frame`]): the bit count in the top 5 bits
/// (count - 1, 1 to 27 bits), then the bits, most significant first. CS
/// rises with SK low, each bit puts DI out with SK low for `half_steps`
/// steps (2 to 16), raises SK for `half_steps`, and reads DO as SK falls,
/// as a Microwire part puts its data out on the rising edge. One word comes
/// back per frame, the bits read at its bottom; CS falls when the frame
/// ends and stays low until the next one.
#[program(side_set = 2, out_count = 1, shift(out_right = false, in_right = false), timing(steps = [2, 3, half_steps, half_steps + 2]))]
pub fn master(half_steps: u8) {
    assert!((2..=16).contains(&half_steps), "microwire::master: 2 to 16 steps a half period");
    let h = half_steps;
    loop {
        pull().side(0);
        shift_out(x, 5).side(0);
        nop().side(2).delay(h - 1);
        #[side(2)]
        for _ in 0..=x {
            shift_out(pins, 1).side(2).delay(h - 1);
            nop().side(3).delay(h - 1);
            shift_in(pins, 1).side(2);
        }
        push().side(2);
    }
}

/// A [`master`] word: the `bits` (1 to 27) of `value`'s bottom, sent most
/// significant first.
pub const fn word(bits: u8, value: u32) -> u32 {
    assert!(bits >= 1 && bits <= 27, "microwire::word: 1 to 27 bits");
    (bits as u32 - 1) << 27 | (value & ((1u32 << bits) - 1)) << (27 - bits as u32)
}

/// A frame for [`spi::master_mode`](super::spi::master_mode) (at the top of
/// a word, `bits` long) as a [`master`] word.
pub const fn for_master(top: u32, bits: u8) -> u32 {
    word(bits, top >> (32 - bits as u32))
}

/// A [`master`] word that erases the word at `address`.
pub const fn erase(address: u16, address_bits: u8) -> u32 {
    master_bits(0b111, address, address_bits)
}

/// A [`master`] word for write disable (EWDS).
pub const fn write_disable(address_bits: u8) -> u32 {
    master_bits(0b100, 0, address_bits)
}

const fn master_bits(command: u32, address: u16, address_bits: u8) -> u32 {
    word(3 + address_bits, command << address_bits | (address as u32 & ((1 << address_bits) - 1)))
}

/// A read of the word at `address`: a frame of [`read_bits`] bits for
/// `spi::master_mode`, at the top of the word. The part answers a dummy 0
/// then the 16 data bits: [`data`].
pub const fn read(address: u16, address_bits: u8) -> u32 {
    frame(0b110, address, address_bits)
}

/// Bits of a read frame: 3 + address + dummy + 16.
pub const fn read_bits(address_bits: u8) -> u8 {
    3 + address_bits + 17
}

/// The word read, from the received frame.
pub const fn data(received: u32) -> u16 {
    received as u16
}

/// Write enable (EWEN): a frame of 3 + `address_bits` bits.
pub const fn write_enable(address_bits: u8) -> u32 {
    frame(0b100, 0b11 << (address_bits - 2), address_bits)
}

/// A write of `value` at `address`: 3 + `address_bits` + 16 bits. The
/// part then programs for up to 10 ms (ready when DO goes high with CS).
pub const fn write(address: u16, value: u16, address_bits: u8) -> u32 {
    frame(0b101, address, address_bits) | (value as u32) << (32 - 3 - address_bits as u32 - 16)
}

/// Bits of a write frame.
pub const fn write_bits(address_bits: u8) -> u8 {
    3 + address_bits + 16
}

const fn frame(command: u32, address: u16, address_bits: u8) -> u32 {
    let bits = 3 + address_bits as u32;
    (command << address_bits | (address as u32 & ((1 << address_bits) - 1))) << (32 - bits)
}
