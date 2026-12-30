//! Reference for adns5020: 1 us steps; SCLK on side-set, SDIO driven low by
//! its direction, NCS on SET.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 59;
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() }
}
#[program(side_set = 1, out_count = 1, set_count = 1, shift(out_right = false, in_right = false), timing(steps = [1, 2, 3, 4, 5, 6, 7, 8, 16, 32, 35], data_dependent))]
pub fn adns(turnaround: u8) {
    assert!(turnaround <= 4);
    loop {
        pull().side(1);
        #[side(1)]
        osr = !osr;
        shift_out(null, 16).side(1);
        // The first bit (R/W) through Y: Y = 1 for a read.
        shift_out(y, 1).side(0);
        if (y != 0).side(0) {
            set(pindirs, 1).side(0);
        } else {
            set(pindirs, 0).side(0);
        }
        nop().side(1);
        #[side(1)]
        x = 6;
        #[side(1)]
        for _ in 0..=x {
            shift_out(pindirs, 1).side(0);
            nop().side(1);
        }
        if (y != 0).side(1) {
            set(pindirs, 0).side(1).delay(turnaround);
            #[side(1)]
            x = 7;
            #[side(1)]
            for _ in 0..=x {
                nop().side(0);
                shift_in(pins, 1).side(1);
            }
            push().side(1);
        } else {
            #[side(1)]
            x = 7;
            #[side(1)]
            for _ in 0..=x {
                shift_out(pindirs, 1).side(0);
                nop().side(1);
            }
            set(pindirs, 0).side(1).delay(15);
            nop().side(1).delay(15);
        }
    }
}
pub fn program() -> Program {
    adns(4)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}
