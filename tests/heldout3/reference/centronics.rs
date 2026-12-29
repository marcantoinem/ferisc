//! Reference for centronics: 1 us steps.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 59;
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 8, ..Pins::default() }
}
#[program(out_count = 8, set_count = 1, shift(out_right = true), timing(steps = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], after_wait = [0, 1, 2, 3], data_dependent))]
pub fn host(setup: u8, strobe: u8, handshake: bool) {
    assert!(setup <= 1 && strobe <= 6);
    loop {
        pull();
        if handshake {
            wait(gpio(8) == 0);
            wait(gpio(9) == 1);
        }
        #[delay(setup)]
        shift_out(pins, 8);
        set(pins, 0).delay(strobe);
        set(pins, 1);
        // The byte is acknowledged: nAck low, then high again.
        if handshake {
            wait(gpio(9) == 0);
            wait(gpio(9) == 1);
        } else {
            nop().delay(7);
        }
    }
}
pub fn program() -> Program {
    host(1, 2, true)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 1)), instr!(set(pindirs, 1)), instr!(osr = !null), instr!(shift_out(pindirs, 8))]
}
