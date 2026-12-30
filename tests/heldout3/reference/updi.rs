//! Reference for updi: 1.25 us steps, 8 to a bit. A command is a header word
//! (bit 0: BREAK first; bits 31:1: bits to send - 1), the line direction of
//! each bit to send, 32 to a word (1 = pull low), then the number of bytes to
//! receive. Each received frame is pushed as its 11 samples (data, parity,
//! stops) in bits 10:0.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 74;
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, in_base: 0, ..Pins::default() }
}
#[program(out_count = 1, set_count = 1, shift(out_right = true, in_right = true, autopull, pull_threshold = 32), timing(steps = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40], after_wait = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16], data_dependent))]
pub fn programmer(bit: u8) {
    assert!([7, 8].contains(&bit));
    loop {
        pull();
        shift_out(x, 1);
        shift_out(y, 31);
        if x != 0 {
            // BREAK: 1.04 ms low, 40 us high.
            set(pindirs, 1);
            x = 25;
            for _ in 0..=x {
                nop().delay(31);
            }
            set(pindirs, 0).delay(31);
        }
        for _ in 0..=y {
            shift_out(pindirs, 1).delay(bit - 2);
        }
        set(pindirs, 0);
        pull();
        y = osr;
        while dec(y) {
            isr = null;
            wait(pin(0) == 0);
            nop().delay(10);
            x = 10;
            for _ in 0..=x {
                shift_in(pins, 1).delay(bit - 2);
            }
            shift_in(null, 21);
            push();
        }
    }
}
pub fn program() -> Program {
    programmer(8)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}

pub fn command(break_first: bool, bytes: &[u8], receive: usize) -> Vec<u32> {
    let mut dirs = Vec::new();
    for &b in bytes {
        dirs.push(true);
        dirs.extend((0..8).map(|i| b >> i & 1 == 0));
        dirs.push(b.count_ones() % 2 == 0);
        dirs.extend([false, false]);
    }
    let mut w = vec![u32::from(break_first) | (dirs.len() as u32 - 1) << 1];
    for c in dirs.chunks(32) {
        w.push(c.iter().enumerate().fold(0, |v, (i, &d)| v | u32::from(d) << i));
    }
    w.push(receive as u32);
    w
}
pub fn received(rx: &[u32]) -> Vec<Option<u8>> {
    rx.iter()
        .map(|&w| {
            let byte = w as u8;
            let ok = (w >> 8 & 1 == 1) == (byte.count_ones() % 2 == 1) && w >> 9 & 3 == 3;
            ok.then_some(byte)
        })
        .collect()
}
