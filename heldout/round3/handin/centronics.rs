//! centronics: your hand-in (see TASKS.md).
//!
//! IEEE 1284 compatibility mode host. D0 to D7 on GPIO 0 to 7 (OUT group,
//! made outputs by `init`), nStrobe on output GPIO 8 (SET group), Busy on
//! input GPIO 8 and nAck on input GPIO 9 (`jmp_pin`). Steps of 0.5 us
//! (`CLKDIV` 29 at 60 MHz).
//!
//! For each byte: wait until Busy is low and nAck high, put the data out,
//! 2 us later pull nStrobe low for 2 us, release it, then wait for the
//! acknowledge (nAck low, then high again) before the next byte. The data
//! stay on the pins until the next byte, at least 4 us after nStrobe rises.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// One step every 30 system clocks: 0.5 us.
pub const CLKDIV: u32 = 29;

/// Input GPIO of Busy.
const BUSY: u32 = 8;
/// Input GPIO of nAck.
const NACK: u32 = 9;

/// Data: OUT group at GPIO 0 (8 pins). nStrobe: SET group at GPIO 8.
/// `jmp pin` reads nAck (input GPIO 9).
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 8, side_base: 0, in_base: 8, jmp_pin: NACK as u8 }
}

/// The host program. Each TX word is one byte (bits 7:0).
#[program(out_count = 8, set_count = 1, timing(steps = [1, 4], after_wait = [1]))]
fn host() {
    loop {
        pull();
        // Start only while Busy is low and nAck is high.
        'ready: loop {
            wait(gpio(BUSY) == 0);
            if jmp_pin() {
                break 'ready;
            }
        }
        // Data, 2 us of set-up, nStrobe low for 2 us.
        shift_out(pins, 8).delay(3);
        set(pins, 0).delay(3);
        set(pins, 1);
        // The acknowledge: nAck pulses low (about 5 us) once the printer has
        // the byte. Watching starts right after nStrobe rises, well before
        // the earliest end of that pulse.
        wait(gpio(NACK) == 0);
        wait(gpio(NACK) == 1).delay(2);
    }
}

/// The program, built.
pub fn program() -> Program {
    host()
}

/// Before enabling: nStrobe high (idle), then D0 to D7 as outputs (driving
/// 0 until the first byte).
pub fn init() -> Vec<u16> {
    vec![
        instr!(set(pins, 1)),
        instr!(osr = !null),
        instr!(shift_out(pindirs, 8)),
    ]
}

/// The host word for one byte.
pub fn byte(value: u8) -> u32 {
    u32::from(value)
}

/// The host words for a run of bytes, one word each.
pub fn bytes(data: &[u8]) -> Vec<u32> {
    data.iter().copied().map(byte).collect()
}
