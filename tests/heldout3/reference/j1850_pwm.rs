//! Reference for j1850_pwm: 1 us steps; each symbol is one byte of the
//! word: active units (8 us) minus 1 in bits 3:0 (15: none), passive
//! units minus 1 in bits 7:4.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 59;
pub fn pins() -> Pins {
    Pins { set_base: 8, ..Pins::default() }
}
#[program(set_count = 2, shift(autopull, out_right = true, pull_threshold = 32), timing(steps = [step, step + 1, 2 * step, 3 * step, 4 * step, 5 * step, 6 * step, 7 * step, 8 * step, 9 * step, 10 * step, 11 * step, 12 * step, 13 * step, 14 * step, 15 * step, 16 * step], data_dependent))]
pub fn pwm(step: u8) {
    assert!([8, 9].contains(&step));
    loop {
        shift_out(x, 4);
        y = 15;
        if x != y {
            for _ in 0..=x {
                set(pins, 1).delay(step - 2);
            }
        }
        set(pins, 2).delay(step - 7);
        shift_out(y, 4);
        while dec(y) {
            nop().delay(step - 2);
        }
    }
}
/// One step of 1 us; the broken copy uses 9 for 9 us units.
pub fn program() -> Program {
    pwm(8)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 2)), instr!(set(pindirs, 3))]
}

fn crc(bytes: &[u8]) -> u8 {
    let mut c = 0xFFu8;
    for &b in bytes {
        c ^= b;
        for _ in 0..8 {
            c = if c & 0x80 != 0 { c << 1 ^ 0x1D } else { c << 1 };
        }
    }
    !c
}

pub fn frame_with(bytes: &[u8], crc_on: bool) -> Vec<u32> {
    let mut sym: Vec<u32> = vec![3 | 1 << 4];
    let mut all = bytes.to_vec();
    if crc_on {
        all.push(crc(bytes));
    } else {
        all.push(crc(bytes) ^ 1);
    }
    for b in all {
        for i in (0..8).rev() {
            sym.push(if b >> i & 1 == 1 { 0 | 1 << 4 } else { 1 });
        }
    }
    // The last bit's passive phase runs into the end of frame.
    *sym.last_mut().unwrap() += 9 << 4;
    while sym.len() % 4 != 0 {
        sym.push(15);
    }
    sym.chunks(4).map(|c| c.iter().enumerate().fold(0, |w, (i, &s)| w | s << (8 * i))).collect()
}
pub fn frame(bytes: &[u8]) -> Vec<u32> {
    frame_with(bytes, true)
}
