//! The reader-to-tag link of 125 kHz RFID tags that can be written (Atmel
//! T5557/T55x7, EM Microelectronic EM4305): the reader sends bits by switching
//! its field off for short gaps. [`field`] drives the antenna driver;
//! [`t55xx_write`] and [`em4305_write`] encode the commands.

use crate::prelude::*;

/// Field driver: each word is a burst of carrier then a gap,
/// `(carrier_periods - 1) | (gap_periods - 1) << 16` ([`burst`]). The
/// carrier is a square wave of `half_steps` steps a half period (2 to 16)
/// on the SET pin; the gap holds it low. Bursts follow each other with
/// 2 steps more of gap each.
#[program(set_count = 1, shift(autopull, out_right = true, pull_threshold = 32), timing(steps = [half_steps, 3 * half_steps + 2], data_dependent))]
pub fn field(half_steps: u8) {
    assert!((2..=16).contains(&half_steps), "rfid::field: 2 to 16 steps a half period");
    loop {
        shift_out(y, 16);
        while {
            set(pins, 1).delay(half_steps - 1);
            set(pins, 0).delay(half_steps - 2);
            dec(y)
        } {}
        shift_out(y, 16);
        #[delay(2 * half_steps - 1)]
        while dec(y) {}
    }
}

/// A word for [`field`]: `carrier` periods of carrier, then `gap` periods
/// of no field (1 to 65,536 each).
pub fn burst(carrier: u32, gap: u32) -> u32 {
    assert!((1..=1 << 16).contains(&carrier) && (1..=1 << 16).contains(&gap), "rfid::burst: 1 to 65,536 periods");
    (carrier - 1) | (gap - 1) << 16
}

/// Bursts for `bits` written to a T55x7: a start gap, then each bit as
/// carrier (24 field clocks for a 0, 56 for a 1) and a write gap, then the
/// field left on for `idle` periods.
pub fn t55xx_bursts(bits: &[bool], idle: u32) -> Vec<u32> {
    let mut words = vec![burst(100, 30)];
    for &b in bits {
        words.push(burst(if b { 56 } else { 24 }, 24));
    }
    words.push(burst(idle, 1));
    words
}

/// The bits of a T55x7 standard write: opcode `10` (page 0), the lock bit,
/// 32 data bits and the 3-bit block address, most significant first.
pub fn t55xx_write(block: u8, data: u32, lock: bool) -> Vec<bool> {
    assert!(block < 8, "rfid::t55xx_write: blocks 0 to 7");
    let mut bits = vec![true, false, lock];
    bits.extend((0..32).rev().map(|i| data >> i & 1 == 1));
    bits.extend((0..3).rev().map(|i| block >> i & 1 == 1));
    bits
}

/// Bursts for `bits` sent to an EM4305: a first field stop (a gap of 55
/// field clocks), then bits of 32 field clocks: a 1 keeps the field on, a 0
/// cuts it for its second half; the field stays on for `idle` periods at
/// the end.
pub fn em4305_bursts(bits: &[bool], idle: u32) -> Vec<u32> {
    // The carrier of the ones before each 0, then of those after the last.
    let carriers: Vec<u32> = bits.split(|&b| !b).map(|ones| 32 * ones.len() as u32).collect();
    let last = carriers.len() - 1;
    let bursts = carriers.iter().enumerate().map(|(i, carrier)| if i < last { burst(carrier + 17, 16) } else { burst(carrier + idle, 1) });
    std::iter::once(burst(64, 55)).chain(bursts).collect()
}

fn with_even_parity(bits: &mut Vec<bool>, value: u32, width: u32) {
    let mut parity = false;
    for i in (0..width).rev() {
        let b = value >> i & 1 == 1;
        bits.push(b);
        parity ^= b;
    }
    bits.push(parity);
}

/// The bits of an EM4305 write word command, in the order sigrok's
/// decoder reads them: a 0, the write command `010` and its even parity,
/// the 4-bit address (least significant first), 2 zero bits and the
/// parity of those 6, 4 data bytes (least significant byte first, each
/// most significant bit first, with even parity), the column parity byte
/// and a stop 0.
pub fn em4305_write(address: u8, data: u32) -> Vec<bool> {
    assert!(address < 16, "rfid::em4305_write: addresses 0 to 15");
    let lsb_first = |v: u32, n: u32| (0..n).fold(0, |r, i| r | (v >> i & 1) << (n - 1 - i));
    let mut bits = vec![false];
    with_even_parity(&mut bits, lsb_first(0b010, 3), 3);
    with_even_parity(&mut bits, lsb_first(u32::from(address), 6), 6);
    let mut column = 0;
    for k in 0..4 {
        let byte = data >> (8 * k) & 0xFF;
        with_even_parity(&mut bits, byte, 8);
        column ^= byte;
    }
    bits.extend((0..8).rev().map(|i| column >> i & 1 == 1));
    bits.push(false);
    bits
}
