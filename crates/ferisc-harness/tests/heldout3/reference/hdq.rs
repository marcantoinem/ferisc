//! Reference for hdq: 5 us steps; the line is driven low by its direction.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 299;
pub fn pins() -> Pins {
    Pins { set_base: 0, in_base: 0, jmp_pin: 0, ..Pins::default() }
}
#[fragment]
fn send_bit() {
    shift_out(x, 1);
    set(pindirs, 1);
    if x != 0 {
        nop().delay(6);
        set(pindirs, 0).delay(31);
    } else {
        nop().delay(18);
        set(pindirs, 0).delay(19);
    }
}
#[program(set_count = 1, shift(out_right = true, in_right = true, pull_threshold = 16), timing(steps = [9, 14, 21, 22, 26, 27, 35, 39, 50, 70, 88, 101], after_wait = [0, 1, 2, 3, 13, 14, 26, 27, 70], data_dependent))]
pub fn hdq(sample: u8) {
    assert!([12, 25].contains(&sample));
    loop {
        pull();
        // Break: 250 us low, 60 us high.
        set(pindirs, 1).delay(31);
        nop().delay(17);
        set(pindirs, 0).delay(11);
        'cmd: loop {
            y = 7;
            for _ in 0..=y {
                send_bit();
            }
            if osr_empty() {
                // The 8 data bits of a write are out.
                break 'cmd;
            }
            if x == 0 {
                // A read: X held the R/W bit.
                y = 7;
                for _ in 0..=y {
                    wait(pin(0) == 0);
                    nop().delay(sample);
                    shift_in(pins, 1);
                    wait(pin(0) == 1);
                }
                shift_in(null, 24);
                push();
                break 'cmd;
            }
        }
        nop().delay(31);
        nop().delay(31);
    }
}
pub fn program() -> Program {
    hdq(12)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}
