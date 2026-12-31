//! Reference for unio: 2.5 us steps, 4 steps per half bit. The host turns a
//! read into half bits (the line direction of each: 1 = pull low) and the
//! program samples the line in every half; autopull and autopush move 20
//! half bits (one byte with its MAK and SAK) per word.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 149;
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, in_base: 0, ..Pins::default() }
}
#[program(out_count = 1, set_count = 1, shift(out_right = false, in_right = false, autopull, pull_threshold = 20, autopush, push_threshold = 20), timing(steps = [1, 2, 3, 4, 5, 35, 259, 260], after_wait = [0, 1, 2, 3, 4, 5, 6], data_dependent))]
pub fn master() {
    loop {
        pull();
        y = osr;
        shift_out(null, 32);
        // Standby: 640 us high, then the start header low.
        set(pindirs, 0);
        x = 7;
        for _ in 0..=x {
            nop().delay(31);
        }
        set(pindirs, 1).delay(2);
        for _ in 0..=y {
            shift_out(pindirs, 1).delay(1);
            shift_in(pins, 1);
        }
    }
}
pub fn program() -> Program {
    master()
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}

/// The half bits of one byte slot: 8 bits, MAK, SAK; `None` releases.
fn slot(byte: Option<u8>, mak: bool) -> u32 {
    let bit = |b: bool| if b { 0b10 } else { 0b01 };
    let mut halves = 0u32;
    for k in (0..8).rev() {
        halves = halves << 2 | byte.map_or(0, |v| bit(v >> k & 1 == 1));
    }
    halves = halves << 2 | bit(mak);
    halves <<= 2; // SAK: released
    halves << 12
}
pub fn read(address: u16, count: u8) -> Vec<u32> {
    let n = 5 + u32::from(count);
    let mut w = vec![20 * n - 1, slot(Some(0x55), true), slot(Some(0xA0), true), slot(Some(0x03), true)];
    w.push(slot(Some((address >> 8) as u8), true));
    w.push(slot(Some(address as u8), true));
    for k in 0..count {
        w.push(slot(None, k + 1 < count));
    }
    w
}
pub fn bytes(rx: &[u32]) -> Option<Vec<u8>> {
    // Sample k of a slot is bit 19 - k.
    let half = |w: u32, k: u32| w >> (19 - k) & 1 == 1;
    let sak_ok = rx[1..].iter().all(|&w| !half(w, 18) && half(w, 19));
    let data = rx[5..].iter().map(|&w| (0..8).fold(0u8, |v, k| v << 1 | u8::from(half(w, 2 * k + 1)))).collect();
    sak_ok.then_some(data)
}
