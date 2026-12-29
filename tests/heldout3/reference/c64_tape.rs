//! Reference for c64_tape: 16 us steps; the host turns the block into pulse
//! codes (2 bits each: 1 = S, 2 = M, 3 = L, 0 = none), 16 to a word.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 959;
pub fn pins() -> Pins {
    Pins { side_base: 8, ..Pins::default() }
}
#[program(side_set = 1, shift(autopull, out_right = true, pull_threshold = 32), timing(steps = [6, 7, 11, 16, 21], data_dependent))]
pub fn pulses() {
    nop().side(1);
    shift_out(x, 2).side(1);
    loop {
        if (x == 0).side(1) {
            shift_out(x, 2).side(1);
            #[side(1)]
            continue;
        }
        #[side(1)]
        y = x;
        nop().side(0);
        #[side(0)]
        for _ in 0..=x {
            nop().side(0).delay(3);
        }
        shift_out(x, 2).side(1);
        #[side(1)]
        while dec(y) {
            nop().side(1).delay(3);
        }
    }
}
pub fn program() -> Program {
    pulses()
}
pub fn init() -> Vec<u16> {
    vec![]
}

const S: u32 = 1;
const M: u32 = 2;
const L: u32 = 3;

fn byte_codes(b: u8, odd_parity: bool, codes: &mut Vec<u32>) {
    codes.extend([L, M]);
    for i in 0..8 {
        codes.extend(if b >> i & 1 == 1 { [M, S] } else { [S, M] });
    }
    let p = (b.count_ones() & 1 == 1) ^ odd_parity;
    codes.extend(if p { [M, S] } else { [S, M] });
}

/// `odd_parity` false gives the broken copy (parity bit = XOR of the bits).
pub fn block_with(data: &[u8], odd_parity: bool) -> Vec<u32> {
    let mut codes = vec![S; 64];
    for b in (0x81..=0x89u8).rev() {
        byte_codes(b, odd_parity, &mut codes);
    }
    for &b in data {
        byte_codes(b, odd_parity, &mut codes);
    }
    byte_codes(data.iter().fold(0, |a, b| a ^ b), odd_parity, &mut codes);
    codes.extend([L, S]);
    codes.chunks(16).map(|c| c.iter().enumerate().fold(0, |w, (i, &k)| w | k << (2 * i))).collect()
}
pub fn block(data: &[u8]) -> Vec<u32> {
    block_with(data, true)
}
