//! sle44xx: SLE 4442 memory card reader (see TASKS.md).
//!
//! RST is GPIO 8 (side-set bit 0), CLK is GPIO 9 (side-set bit 1). I/O is
//! GPIO 0, open drain: its output value stays 0 and the program pulls it low
//! with its direction (SET and OUT are I/O, as directions); IN starts at I/O.
//!
//! Steps are 4 us (`CLKDIV` 239): every CLK half is 4 steps, 16 us, or
//! more. In a command, I/O changes 4 us after CLK falls; data from the card
//! is read 8 us after CLK rises.
//!
//! Each operation is two TX words:
//!
//! 1. `pulses - 1`: the CLK pulses of the read phase (the read phase
//!    samples I/O in each of them);
//! 2. a header: bit 0 = 1 for an answer to reset, else 0 and bits 23:1 the
//!    first 23 command bits *inverted* (a 1 pulls I/O low), least
//!    significant first. The 24th command bit (bit 7 of the data byte) must
//!    be 0: the program sends it as I/O low on its own CLK pulse, keeps I/O
//!    low, and makes the stop condition on a separate 25th CLK pulse, by
//!    releasing I/O while CLK is high.
//!
//! The samples go into RX words of 8 (autopush), least significant first,
//! so a byte is the top 8 bits of its word. A command's read phase has one
//! pulse more than its bits (the pulse that ends it): its sample stays in
//! ISR, which the next operation clears.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// 4 us steps: 240 system clocks.
pub const CLKDIV: u32 = 239;

/// RST, CLK on GPIO 8, 9 (side-set); I/O on GPIO 0 (SET, OUT, IN).
pub fn pins() -> Pins {
    Pins {
        out_base: 0,
        set_base: 0,
        side_base: 8,
        in_base: 0,
        jmp_pin: 0,
    }
}

/// Side-set values: bit 0 RST, bit 1 CLK.
const IDLE: u8 = 0;
const RST: u8 = 1;
const CLK: u8 = 2;

#[program(
    side_set = 2,
    set_count = 1,
    out_count = 1,
    shift(autopush, push_threshold = 8, in_right, out_right),
    timing(steps = [1, 2, 3, 4, 6, 8, 9, 10])
)]
pub fn sle4442() {
    loop {
        pull().side(IDLE);
        #[side(IDLE)]
        y = osr; // CLK pulses of the read phase, minus one
        pull().side(IDLE); // header
        #[side(IDLE)]
        isr = null; // drop the sample of the last pulse of a command
        shift_out(x, 1).side(IDLE);
        if (x != 0).side(IDLE) {
            // Answer to reset: RST high, a CLK pulse, RST low.
            nop().side(RST).delay(3);
            nop().side(RST | CLK).delay(3);
            nop().side(RST).delay(3);
            nop().side(IDLE).delay(3); // RST falls: the card sends bit 0
        } else {
            // Start: CLK high with I/O released, then I/O falls.
            nop().side(CLK).delay(1);
            set(pindirs, 1).side(CLK).delay(1); // I/O falls while CLK is high
            #[side(IDLE)]
            x = 22; // CLK falls
            #[side(IDLE)]
            for _ in 0..=x {
                shift_out(pindirs, 1).side(IDLE).delay(2); // I/O while CLK is low
                nop().side(CLK).delay(3); // the card reads on the rising edge
            }
            // Bit 23 (always 0): a full CLK pulse of its own.
            set(pindirs, 1).side(IDLE).delay(2);
            nop().side(CLK).delay(3);
            // Stop on a 25th pulse: I/O stays low, CLK rises, I/O rises
            // while CLK is high, CLK falls.
            nop().side(IDLE).delay(3);
            nop().side(CLK).delay(1);
            set(pindirs, 0).side(CLK).delay(1); // stop: I/O rises while CLK is high
            nop().side(IDLE).delay(3); // CLK falls: the card sends bit 0
        }
        // Read phase: Y + 1 CLK pulses, I/O read in each.
        nop().side(IDLE).delay(3);
        #[side(IDLE)]
        #[delay(3)]
        for _ in 0..=y {
            nop().side(CLK).delay(1); // CLK rises
            shift_in(pins, 1).side(CLK).delay(1); // read I/O 8 us later
        }
    }
}

/// The program, built.
pub fn program() -> Program {
    sle4442()
}

/// I/O output value 0 and released; RST and CLK low.
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}

/// The header word of a command: control, address, data (bit 7 of data must
/// be 0), inverted, above bit 0 = 0.
fn command(control: u8, address: u8, data: u8) -> u32 {
    let bits = control as u32 | (address as u32) << 8 | ((data & 0x7F) as u32) << 16;
    (!bits & 0x7F_FFFF) << 1
}

/// Answer to reset: 32 pulses after RST falls, 32 bits read.
pub fn atr() -> Vec<u32> {
    vec![31, 1]
}

/// Read main memory from `address` to 255: (256 - address) * 8 bits, then
/// one more pulse.
pub fn read_main(address: u8) -> Vec<u32> {
    let bits = (256 - address as u32) * 8;
    vec![bits, command(0x30, address, 0)]
}

/// Read protection memory: 32 bits, then one more pulse.
pub fn read_protection() -> Vec<u32> {
    vec![32, command(0x34, 0, 0)]
}

/// The bytes read, one per RX word (bits 31:24).
pub fn bytes(rx: &[u32]) -> Vec<u8> {
    rx.iter().map(|&w| (w >> 24) as u8).collect()
}
