//! Reference for ieee488: 1 us steps; DAV on side-set, EOI on SET.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 59;
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 9, side_base: 8, ..Pins::default() }
}
#[program(side_set = 1, out_count = 8, set_count = 1, shift(out_right = true), timing(steps = [1, 2, 3, 4, 5, 6, 7], after_wait = [0, 1, 2, 3, 4, 5], data_dependent))]
pub fn talker(settle: u8, handshake: bool) {
    assert!(settle <= 1);
    loop {
        pull().side(1);
        #[side(1)]
        osr = !osr;
        wait(gpio(8) == 1).side(1);
        wait(gpio(9) == 0).side(1);
        shift_out(pins, 8).side(1);
        shift_out(x, 1).side(1);
        if (x == 0).side(1) {
            set(pins, 0).side(1);
        } else {
            set(pins, 1).side(1);
        }
        nop().side(1).delay(settle);
        if handshake {
            wait(gpio(9) == 1).side(0);
        } else {
            nop().side(0).delay(4);
        }
        #[side(1)]
        pins = null;
        set(pins, 1).side(1);
    }
}
pub fn program() -> Program {
    talker(1, true)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 1)), instr!(set(pindirs, 1)), instr!(osr = !null), instr!(shift_out(pindirs, 8)), instr!(pins = null)]
}
