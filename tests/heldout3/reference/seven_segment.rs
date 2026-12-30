//! Reference for seven_segment: 10 us steps; digits on for 100 steps.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 599;
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 8, ..Pins::default() }
}
/// `blank`: extra steps with no select between digits; `on`: steps a digit is on.
#[program(out_count = 8, set_count = 4, shift(out_right = true), timing(steps = [1, 2, 3, 4, 5, blank + 1, blank + 2, blank + 3, blank + 4, on + 1], data_dependent))]
pub fn mux(blank: u8, on: u8) {
    assert!([1, 5].contains(&blank) && [99, 109].contains(&on));
    osr = !null;
    shift_out(pindirs, 8);
    pull();
    x = osr;
    loop {
        pull().noblock();
        x = osr;
        for digit in 0..4u8 {
            shift_out(pins, 8);
            set(pins, 1 << digit).delay(31);
            nop().delay(31);
            nop().delay(31);
            nop().delay(on - 96);
            set(pins, 0).delay(blank);
        }
    }
}
pub fn program() -> Program {
    mux(1, 99)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0))]
}
