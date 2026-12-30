//! hdq: TI HDQ battery gauge host (see TASKS.md).
//!
//! HDQ is GPIO 0, open drain: its output value stays 0 (`init`) and the
//! program switches its direction (1 = pull low, 0 = release). It is the
//! SET, OUT and IN pin. Steps are 5 us (`CLKDIV` 299 at 60 MHz).
//!
//! One host word per command: bits 6:0 the address, bit 7 = 1 for a write,
//! bits 15:8 the data of a write. Each command is a break (260 us low,
//! 70 us high), then the command byte least significant bit first, and the
//! data byte for a write: a bit is a fall every 210 us, low 40 us for a 1
//! and 115 us for a 0. A read then takes the gauge's 8 bits, sampling the
//! line 65 to 70 us after each fall, and pushes the byte (RX word bits 7:0).
//! The line is high for at least 300 us before every break.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// The CLKDIV register of the state machine: whole cycles in bits 15:0,
/// fraction (1/256) in bits 23:16 (docs/architecture.md, "clock divider").
/// 299: one step every 300 clocks, 5 us.
pub const CLKDIV: u32 = 299;

/// The pin bases of the state machine: everything on GPIO 0.
pub fn pins() -> Pins {
    Pins {
        out_base: 0,
        set_base: 0,
        side_base: 0,
        in_base: 0,
        jmp_pin: 0,
    }
}

/// HDQ host, 5 us steps.
#[program(
    set_count = 1,
    out_count = 1,
    shift(in_right = true, out_right = true),
    timing(steps = [5, 8, 13, 14, 15, 52, 66], after_wait = [13, 66])
)]
pub fn hdq_host() {
    loop {
        // The line high at least 300 us before each break (the first one
        // included).
        wait(pin(0) == 1);
        nop().delay(31);
        nop().delay(27);
        pull();
        x = osr;
        shift_out(null, 7);
        shift_out(y, 1); // R/W: 1 = write
        osr = !x; // a 1 bit leaves the line low
        // Break: 52 steps (260 us) low, up to the release at the top of the
        // bit loop.
        set(pindirs, 1).delay(31);
        if y == 0 {
            #[delay(1)]
            x = 7; // read: the command byte
        } else {
            x = 15; // write: the command and data bytes
        }
        nop().delay(16);
        // Bits: 42 steps (210 us) from fall to fall.
        #[delay(3)]
        for _ in 0..=x {
            set(pindirs, 0).delay(13); // released 70 us (the break's end)
            set(pindirs, 1).delay(7); // fall, 40 us low
            shift_out(pindirs, 1).delay(14); // released for a 1, 75 us more for a 0
            set(pindirs, 0);
        }
        // 140 us after the last fall: the gauge answers 190 us after it at
        // the earliest.
        if y == 0 {
            y = 7;
            for _ in 0..=y {
                wait(pin(0) == 1);
                wait(pin(0) == 0);
                nop().delay(11);
                shift_in(pins, 1); // 65 to 70 us after the fall
            }
            shift_in(null, 24); // the byte in bits 7:0
            push();
        }
    }
}

/// The program, built.
pub fn program() -> Program {
    hdq_host()
}

/// Run with EXEC before enabling: output value 0, line released.
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}

/// The host word of a read of register `address` (0 to 127). The RX word
/// that answers it holds the byte in bits 7:0.
pub fn read(address: u8) -> Vec<u32> {
    vec![u32::from(address & 0x7F)]
}

/// The host word of a write of `data` to register `address`.
pub fn write(address: u8, data: u8) -> Vec<u32> {
    vec![u32::from(address & 0x7F) | 0x80 | u32::from(data) << 8]
}
