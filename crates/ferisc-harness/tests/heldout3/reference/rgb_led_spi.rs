//! Reference for rgb_led_spi: 1 MHz clock (500 ns steps).
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 29;
pub fn pins() -> Pins {
    Pins { out_base: 8, side_base: 9, ..Pins::default() }
}
#[program(side_set = 1, out_count = 1, shift(out_right = false), timing(steps = [1, 2, 4, 6, 41, 8 + 33 * (latch_loops + 1)], data_dependent))]
pub fn ws2801(latch_loops: u8) {
    assert!([7, 31].contains(&latch_loops));
    loop {
        pull().side(0);
        shift_out(null, 7).side(0);
        shift_out(y, 1).side(0);
        #[side(0)]
        x = 23;
        #[side(0)]
        for _ in 0..=x {
            shift_out(pins, 1).side(0);
            nop().side(1);
        }
        if (y != 0).side(0) {
            #[side(0)]
            x = latch_loops;
            #[side(0)]
            for _ in 0..=x {
                nop().side(0).delay(15);
                nop().side(0).delay(15);
            }
        }
    }
}
pub fn program() -> Program {
    ws2801(31)
}
pub fn init() -> Vec<u16> {
    vec![]
}
