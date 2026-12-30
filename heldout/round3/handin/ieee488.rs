//! ieee488: IEEE-488 (GPIB) talker, three-wire source handshake.
//!
//! Pins: DIO1..DIO8 on GPIO 0..7 (driven, a 1 on DIO is a low level), DAV
//! on output GPIO 8, EOI on output GPIO 9; NRFD on input GPIO 8, NDAC on
//! input GPIO 9. Every signal is active low.
//!
//! OUT group: GPIO 0..9 (DIO1..8, DAV, EOI), written whole with
//! `mov pins`. SET group: GPIO 8 alone (DAV), so DAV can move without
//! touching the data. One step is 1 us (60 clocks).
//!
//! Per byte: idle levels (DIO, EOI released, DAV high), take the word from
//! the TX FIFO, build the pin levels, wait for NDAC low then NRFD high, put
//! DIO and EOI out (DAV still high), 3 us later take DAV low, wait for NDAC
//! high, take DAV high; one step later DIO and EOI go back to idle.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// 60 clocks a step: 1 us.
pub const CLKDIV: u32 = 59;

/// OUT from GPIO 0 (10 pins), SET on GPIO 8 (DAV). The waits use absolute
/// GPIO numbers (NRFD = input 8, NDAC = input 9).
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 8, side_base: 0, in_base: 0, jmp_pin: 0 }
}

/// The program, built.
pub fn program() -> Program {
    gpib_talker()
}

/// Idle levels on GPIO 0..9 (all high: nothing asserted, DAV high), then
/// GPIO 0..7 (and the rest of the OUT group) as outputs.
pub fn init() -> Vec<u16> {
    vec![
        ferisc::instr!(pins = !null),
        ferisc::instr!(osr = !null),
        ferisc::instr!(shift_out(pindirs, 10)),
    ]
}

/// The TX word for one byte, with EOI or not (bit 8).
pub fn word(byte: u8, eoi: bool) -> u32 {
    u32::from(byte) | u32::from(eoi) << 8
}

/// The talker. ISR shifts left so the pin word is built from the top.
#[program(
    out_count = 10,
    set_count = 1,
    shift(in_right = false, out_right = true),
    timing(steps = [1, 3], after_wait = [1])
)]
fn gpib_talker() {
    loop {
        // Nothing asserted: DIO and EOI high, DAV high.
        pins = !null;
        pull();
        // OSR = !word: bits 7:0 the DIO levels, bit 8 the EOI level.
        osr = !osr;
        shift_out(x, 8);
        isr = null;
        shift_in(osr, 1); // EOI level -> bit 9
        y = 1;
        shift_in(y, 1); // DAV high -> bit 8
        shift_in(x, 8); // DIO levels -> bits 7:0
        wait(gpio(9) == 0); // NDAC low: the previous byte is done
        wait(gpio(8) == 1); // NRFD high: all listeners ready
        // DIO and EOI out, DAV still high; 3 us later DAV low.
        #[delay(2)]
        pins = isr;
        set(pins, 0); // DAV low
        wait(gpio(9) == 1); // NDAC high: accepted
        set(pins, 1); // DAV high
    }
}
