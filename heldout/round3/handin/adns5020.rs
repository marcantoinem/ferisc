//! adns5020: Avago ADNS-5020 serial port host (see TASKS.md).
//!
//! SCLK on output GPIO 8 and NCS on output GPIO 9 are the side-set pins
//! (bit 0 SCLK, bit 1 NCS). SDIO on GPIO 0 is open drain: its output value
//! stays 0 and the OUT / SET group (GPIO 0, one pin) switches its
//! direction; the IN group starts at GPIO 0.
//!
//! One step is 250 ns (CLKDIV 14: 15 system clocks). SCLK is low 4 steps
//! and high 4 steps (500 kHz). In each bit SCLK falls at step 0; we change
//! SDIO at step 1 (write) or sample it at step 3 (read, just before the
//! rising edge, as the sensor drives it after the falling edge); SCLK rises
//! at step 4.
//!
//! Host word: bit 15 = 1 for a write, bits 14:8 the address, bits 7:0 the
//! data (bits 15:8 are thus the address byte on the wire). RX word for each
//! read: the byte in bits 7:0.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// The CLKDIV register of the state machine: whole cycles in bits 15:0,
/// fraction (1/256) in bits 23:16 (docs/architecture.md, "clock divider").
/// 14: one step every 15 clocks, 250 ns at 60 MHz.
pub const CLKDIV: u32 = 14;

/// Side-set: SCLK high, NCS low (idle, selected).
const HI: u8 = 0b01;
/// Side-set: SCLK low, NCS low.
const LO: u8 = 0b00;

/// ADNS-5020 serial port host, 250 ns steps.
#[program(
    side_set = 2,
    out_count = 1,
    set_count = 1,
    shift(in_right = false, out_right = false),
    timing(steps = [1, 3, 4, 5, 6, 8, 12, 13, 15, 20, 33], data_dependent)
)]
fn adns5020_host() {
    // Once: NCS low (SCLK high), then 4 us before the first command.
    nop().side(HI).delay(7);
    nop().side(HI).delay(7);
    loop {
        pull().side(HI);
        // y = the write flag (bit 15); OSR = the inverted word, the address
        // byte at the top: `out pindirs` drives SDIO low for a 0 bit.
        #[side(HI)]
        x = osr;
        shift_out(null, 16).side(HI);
        shift_out(y, 1).side(HI);
        #[side(HI)]
        osr = !x;
        shift_out(null, 16).side(HI);
        #[side(HI)]
        x = 7;
        // Address byte: 8 bits of 8 steps.
        #[side(HI)]
        for _ in 0..=x {
            nop().side(LO); // t = 0: SCLK falls
            shift_out(pindirs, 1).side(LO).delay(2); // t = 1: SDIO
            nop().side(HI).delay(2); // t = 4: SCLK rises
        } // t = 7: jmp x--
        if (y == 0).side(HI) {
            // Read (t = 8: the jmp). Release SDIO 5 steps after the last
            // rising edge, first falling edge of the data 20 steps (5 us)
            // after it.
            set(pindirs, 0).side(HI).delay(7); // t = 9
            #[side(HI)]
            #[delay(6)]
            x = 7; // t = 17
            #[side(HI)]
            for _ in 0..=x {
                nop().side(LO).delay(2); // t = 0: SCLK falls (t = 24 the first time)
                shift_in(pins, 1).side(LO); // t = 3: sample
                nop().side(HI).delay(2); // t = 4: SCLK rises
            } // t = 7: jmp x--
            push().side(HI); // then at least 12 steps (3 us) to the next falling edge
        } else {
            // Write: the data byte (t = 9), then release SDIO and wait 33 us
            // from the last rising edge to the next command's first falling
            // edge.
            #[side(HI)]
            x = 7;
            #[side(HI)]
            for _ in 0..=x {
                nop().side(LO);
                shift_out(pindirs, 1).side(LO).delay(2);
                nop().side(HI).delay(2);
            }
            set(pindirs, 0).side(HI).delay(7);
            #[side(HI)]
            x = 6;
            #[side(HI)]
            #[delay(7)]
            for _ in 0..=x {
                nop().side(HI).delay(7); // 7 rounds of 16 steps
            }
        }
    }
}

/// The pin bases of the state machine.
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, side_base: 8, in_base: 0, jmp_pin: 0 }
}

/// The program, built.
pub fn program() -> Program {
    adns5020_host()
}

/// Instructions the host runs with EXEC before enabling: SDIO's output
/// value 0 (released, as its direction is input) with NCS high and SCLK
/// low, then SCLK high (NCS still high), so that SCLK reaches its idle
/// level while the sensor is deselected. The program then takes NCS low.
pub fn init() -> Vec<u16> {
    vec![
        instr!(side_set = 2; set(pins, 0).side(0b10)),
        instr!(side_set = 2; set(pindirs, 0).side(0b11)),
    ]
}

/// A write of `data` to register `address` (bit 7 of the address ignored).
pub fn write(address: u8, data: u8) -> Vec<u32> {
    vec![0x8000 | u32::from(address & 0x7F) << 8 | u32::from(data)]
}

/// A read of register `address`: one RX word, the byte.
pub fn read(address: u8) -> Vec<u32> {
    vec![u32::from(address & 0x7F) << 8]
}
