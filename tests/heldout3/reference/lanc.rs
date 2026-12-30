//! Reference for lanc: 4 us steps, 26 to a bit; X is also the wait timeout.
//! Every bit of the frame is driven from OSR (the command's 16 bits, then
//! zeros: released) and sampled into ISR; the last 32 samples are bytes 4-7.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 239;
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, in_base: 0, ..Pins::default() }
}
#[program(wait_timeout, out_count = 1, set_count = 1, shift(out_right = true, in_right = true), timing(steps = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 22, 23, 24, 25, 26, 27, 28, 29, 30], after_wait = [0, 1, 2, 3, 4, 5, 6, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40], data_dependent))]
pub fn controller(release: u8) {
    assert!([21, 24].contains(&release));
    'frame: loop {
        // A frame starts after 600 us high (bytes are at most 400 us apart).
        x = !null;
        wait(pin(0) == 1);
        y = 4;
        for _ in 0..=y {
            x = 31;
            wait(pin(0) == 0);
            if x != 0 {
                continue 'frame;
            }
        }
        y = status;
        if y != 0 {
            continue 'frame;
        }
        pull();
        y = 7;
        for _ in 0..=y {
            x = !null;
            wait(pin(0) == 1);
            x = !null;
            wait(pin(0) == 0);
            nop().delay(24);
            x = 7;
            for _ in 0..=x {
                shift_out(pindirs, 1).delay(12);
                shift_in(pins, 1).delay(release - 14);
                set(pindirs, 0).delay(24 - release);
            }
        }
        isr = !isr;
        push();
    }
}
pub fn program() -> Program {
    controller(21)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}
