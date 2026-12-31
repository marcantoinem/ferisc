//! Reference for cjtag: 500 ns steps; TCKC on side-set, TMSC driven low by
//! its direction. A transaction is a header word (bit 0: escape first; bits
//! 31:1: TCKC cycles - 1) and then the TMSC direction of each cycle, 32 to a
//! word (1 = pull low, 0 = release); the program samples TMSC on every
//! rising edge and pushes the samples, 32 to a word, the first in bit 0.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 29;
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() }
}
#[program(side_set = 1, out_count = 1, set_count = 1, shift(out_right = true, in_right = true, autopull, pull_threshold = 32, autopush, push_threshold = 32), timing(steps = [1, 2, 3, 4, 5, 6, 7], after_wait = [0, 1, 2, 3, 4, 5, 6, 7], data_dependent))]
pub fn probe(toggles: u8) {
    assert!([6, 8].contains(&toggles));
    loop {
        pull().side(0);
        shift_out(x, 1).side(0);
        shift_out(y, 31).side(0);
        #[side(0)]
        isr = null;
        if (x != 0).side(0) {
            // Escape: TMSC edges with TCKC high.
            nop().side(1);
            for _ in 0..toggles / 2 {
                set(pindirs, 1).side(1);
                set(pindirs, 0).side(1);
            }
            nop().side(0);
        }
        #[side(1)]
        for _ in 0..=y {
            shift_out(pindirs, 1).side(0);
            shift_in(pins, 1).side(1);
        }
        set(pindirs, 0).side(0);
        push().side(0);
    }
}
pub fn program() -> Program {
    probe(6)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}

fn words(escape: bool, dirs: &[bool]) -> Vec<u32> {
    let mut w = vec![u32::from(escape) | ((dirs.len() as u32 - 1) << 1)];
    for c in dirs.chunks(32) {
        w.push(c.iter().enumerate().fold(0, |v, (i, &d)| v | u32::from(d) << i));
    }
    w
}
pub fn activate() -> Vec<u32> {
    let bits = [0, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0];
    words(true, &bits.map(|b| b == 0))
}
pub fn scan(pairs: &[(bool, bool)]) -> Vec<u32> {
    // nTDI = !tdi on the line: pull low when TDI is 1.
    let dirs: Vec<bool> = pairs.iter().flat_map(|&(tms, tdi)| [tdi, !tms, false]).collect();
    words(false, &dirs)
}
pub fn tdo(rx: &[u32], n: usize) -> Vec<bool> {
    let total = 3 * n;
    let mut samples = Vec::new();
    for (k, &w) in rx.iter().enumerate() {
        let m = (total - 32 * k).min(32);
        if 32 * k >= total {
            break;
        }
        // A full word holds sample j in bit j; the last, partial one in
        // bits 32 - m up.
        let base = if m == 32 { 0 } else { 32 - m };
        samples.extend((0..m).map(|j| w >> (base + j) & 1 == 1));
    }
    (0..n).map(|i| samples[3 * i + 2]).collect()
}
