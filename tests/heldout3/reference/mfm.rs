//! Reference for mfm: 3 clocks a step, 20 steps a cell; the previous data bit in
//! Y, the filler byte 0x4E kept in ISR.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 2;
pub fn pins() -> Pins {
    Pins { set_base: 8, ..Pins::default() }
}
#[program(set_count = 1, shift(out_right = false, in_right = false), timing(steps = [5, 15, 35, 55, 75], data_dependent))]
pub fn mfm(d: [u8; 7], filler: bool) {
    loop {
        shift_out(null, 23);
        shift_out(x, 1);
        if x != 0 {
            // 0x4489: pulses at cells 1, 5, 8, 12, 15.
            // X is 1 here and counts the two halves.
            #[delay(d[0])]
            y = 1;
            for _ in 0..=x {
                set(pins, 1).delay(4);
                set(pins, 0).delay(31);
                nop().delay(31);
                nop().delay(10);
                set(pins, 1).delay(4);
                set(pins, 0).delay(31);
                nop().delay(21);
            }
            set(pins, 1).delay(4);
            set(pins, 0).delay(d[6]);
        } else {
            loop {
                shift_out(x, 1);
                if x != 0 {
                    #[delay(20)]
                    y = 1;
                    set(pins, 1).delay(4);
                    set(pins, 0).delay(d[1]);
                } else {
                    if y != 0 {
                        nop().delay(d[2]);
                    } else {
                        set(pins, 1).delay(4);
                        set(pins, 0).delay(d[3]);
                    }
                    #[delay(d[4])]
                    y = 0;
                }
                if osr_empty() {
                    break;
                }
                nop().delay(d[5]);
            }
        }
        if filler {
            x = isr;
            pull().noblock();
        } else {
            nop();
            pull();
        }
    }
}
/// 3 clocks a step, 20 steps a cell.
pub fn program() -> Program {
    mfm([22, 3, 7, 3, 20, 4, 5], true)
}
pub fn init() -> Vec<u16> {
    vec![
        instr!(set(pins, 0)),
        instr!(set(pindirs, 1)),
        instr!(isr = null),
        instr!(x = 9),
        instr!(shift_in(x, 5)),
        instr!(x = 14),
        instr!(shift_in(x, 3)),
        instr!(y = 1),
        instr!(pull()),
    ]
}
