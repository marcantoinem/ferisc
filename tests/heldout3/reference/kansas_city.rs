//! Reference for kansas_city: 390.625 clocks a step, a 2400 Hz half is 32
//! steps.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 389 | 160 << 16;
pub fn pins() -> Pins {
    Pins { set_base: 8, ..Pins::default() }
}
#[fragment]
fn send_bit() {
    // Y = the bit. Every half is 32 steps (2400 Hz) or 64 (1200 Hz); the
    // way back to the next bit is in the last half.
    if y != 0 {
        x = 6;
        for _ in 0..=x {
            set(pins, 1).delay(31);
            set(pins, 0).delay(30);
        }
        set(pins, 1).delay(31);
        set(pins, 0).delay(26);
    } else {
        x = 2;
        for _ in 0..=x {
            set(pins, 1).delay(31);
            nop().delay(31);
            set(pins, 0).delay(31);
            nop().delay(30);
        }
        set(pins, 1).delay(31);
        nop().delay(31);
        set(pins, 0).delay(31);
        nop().delay(27);
    }
}
#[program(set_count = 1, shift(out_right = true, in_right = false, pull_threshold = stop_bits + 8), timing(steps = [32, 64], data_dependent))]
pub fn kcs(stop_bits: u8) {
    assert!([1, 2].contains(&stop_bits));
    loop {
        y = status;
        if y != 0 {
            #[delay(4)]
            isr = !null;
        } else {
            pull();
            isr = null;
            y = !null;
            shift_in(y, stop_bits);
            shift_in(osr, 8);
            shift_in(null, 1);
        }
        osr = isr;
        while {
            shift_out(y, 1);
            send_bit();
            !osr_empty()
        } {}
        // The last stop bit, with the way to the next frame in its last half.
        #[delay(2)]
        x = 6;
        for _ in 0..=x {
            set(pins, 1).delay(31);
            set(pins, 0).delay(30);
        }
        set(pins, 1).delay(31);
        set(pins, 0).delay(19);
    }
}
pub fn program() -> Program {
    kcs(2)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pindirs, 1))]
}
