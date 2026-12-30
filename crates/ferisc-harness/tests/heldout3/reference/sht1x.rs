//! Reference for sht1x: 1 us steps; SCK on side-set, DATA driven low by its
//! direction.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 59;
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() }
}
#[program(side_set = 1, out_count = 1, set_count = 1, shift(out_right = false, in_right = false), timing(steps = [1, 2, 3, 4, 5, 6], after_wait = [0, 1, 2, 3], data_dependent))]
pub fn sht(ack: bool) {
    loop {
        pull().side(0);
        // Transmission start.
        nop().side(1);
        set(pindirs, 1).side(1);
        nop().side(0);
        nop().side(1);
        set(pindirs, 0).side(1);
        nop().side(0);
        #[side(0)]
        osr = !osr;
        shift_out(null, 24).side(0);
        #[side(0)]
        x = 7;
        #[side(1)]
        for _ in 0..=x {
            shift_out(pindirs, 1).side(0);
            nop().side(1);
        }
        set(pindirs, 0).side(0);
        nop().side(1);
        nop().side(0);
        // Measurement: the ACK ends, then DATA low when done.
        wait(pin(0) == 1).side(0);
        wait(pin(0) == 0).side(0);
        #[side(0)]
        y = 2;
        #[side(0)]
        for _ in 0..=y {
            #[side(0)]
            x = 7;
            #[side(0)]
            for _ in 0..=x {
                nop().side(1);
                shift_in(pins, 1).side(0);
            }
            if ack {
                if (y != 0).side(0) {
                    set(pindirs, 1).side(0);
                    nop().side(1);
                    set(pindirs, 0).side(0);
                } else {
                    nop().side(0);
                    nop().side(1);
                    nop().side(0);
                }
            } else {
                nop().side(0);
                nop().side(1);
                nop().side(0);
            }
        }
        push().side(0);
    }
}
pub fn program() -> Program {
    sht(true)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}
