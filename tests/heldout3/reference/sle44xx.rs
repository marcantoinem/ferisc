//! Reference for sle44xx: 10 us steps; CLK on side-set, RST on SET, I/O
//! driven low by its direction. A transaction is two words: what to send
//! (bit 0: 1 = a command, then the I/O directions to shift out) and the
//! number of CLK pulses to read, minus 1.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 599;
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 8, in_base: 0, side_base: 9, ..Pins::default() }
}
#[program(side_set = 1, out_count = 1, set_count = 1, shift(out_right = true, in_right = true, autopush, push_threshold = 8), timing(steps = [1, 2, 3, 4, 5, 6], after_wait = [0, 1, 2, 3], data_dependent))]
pub fn reader() {
    loop {
        pull().side(0);
        shift_out(x, 1).side(0);
        if (x != 0).side(0) {
            nop().side(1);
            shift_out(pindirs, 1).side(1);
            #[side(0)]
            y = 24;
            #[side(1)]
            for _ in 0..=y {
                shift_out(pindirs, 1).side(0);
                nop().side(1);
            }
            shift_out(pindirs, 1).side(1);
            nop().side(0);
        } else {
            set(pins, 1).side(0);
            nop().side(1);
            nop().side(0);
            set(pins, 0).side(0);
        }
        pull().side(0);
        #[side(0)]
        x = osr;
        #[side(0)]
        isr = null;
        #[side(0)]
        for _ in 0..=x {
            nop().side(1);
            shift_in(pins, 1).side(1);
            nop().side(0);
        }
    }
}
pub fn program() -> Program {
    reader()
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}

fn command(ctrl: u8, addr: u8, data: u8, pulses: u32) -> Vec<u32> {
    let bits = u32::from(ctrl) | u32::from(addr) << 8 | u32::from(data) << 16;
    // Directions: start (drive), 24 bits (drive for a 0), stop: drive, then
    // release with CLK high.
    let dirs = 1 | (!bits & 0xFF_FFFF) << 1 | 1 << 25;
    vec![1 | dirs << 1, pulses - 1]
}
pub fn atr() -> Vec<u32> {
    vec![0, 31]
}
pub fn read_main(address: u8) -> Vec<u32> {
    command(0x30, address, 0, 8 * (256 - u32::from(address)) + 1)
}
pub fn read_protection() -> Vec<u32> {
    command(0x34, 0, 0, 33)
}
pub fn bytes(rx: &[u32]) -> Vec<u8> {
    rx.iter().map(|w| (w >> 24) as u8).collect()
}
