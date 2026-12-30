//! adb: Apple Desktop Bus host (see TASKS.md).
//!
//! The ADB line is GPIO 0, open drain: the program only writes the pin
//! direction (1 pulls the line low, 0 releases it); the output value stays 0
//! (`init`). A step is 1 us (60 system clocks).
//!
//! One host word per transaction, shifted out most significant bit first:
//!
//! - bits 31:23: the directions of the 8 command bits and the stop bit (the
//!   inverse of each bit's value: 1 where the bit is 0);
//! - bit 22: 1 for a Listen, 0 for a Talk;
//! - bits 21:4 (Listen): the directions of the start bit, the 16 data bits
//!   and the stop bit, inverted the same way; bit 3 (Listen): 1, read after
//!   the data to end the transaction.
//!
//! A bit cell (100 us) is: the line pulled low at 0, the bit's direction
//! written at 35 us (released for a 1), the line released at 65 us.
//! Attention is 800 us low, Sync 65 us high. After a Listen's command stop
//! bit, the data start bit goes low 200 us after the stop bit's low part
//! ends. After a Talk's, the program polls the line every 10 us from 42 us to
//! 342 us after the end of the stop bit's low part; when it finds the
//! line low (the device's start bit), it times each following bit from its
//! falling edge and samples it 50 us later (low: a 0), for 16 data bits and
//! the stop bit.
//!
//! Every transaction pushes one RX word: for a Talk that a device answered,
//! bit 17 set, the 16 data bits in 16:1 and the stop bit sample in bit 0;
//! 0 when no device answered, and for a Listen. The line is then left high
//! for at least 400 us before the next word is taken.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// 60 system clocks a step: 1 us at 60 MHz.
pub const CLKDIV: u32 = 59;

/// Everything on GPIO 0 (`jmp pin` too).
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, side_base: 0, in_base: 0, jmp_pin: 0 }
}

/// One bit cell of 100 steps, Y + 1 times, from the directions at the top
/// of OSR. Starts with the line going low; ends 35 steps after the line
/// was released at 65.
#[fragment]
fn cells() {
    #[delay(2)]
    for _ in 0..=y {
        set(pindirs, 1).delay(31); // 0: low
        nop().delay(2);
        shift_out(pindirs, 1).delay(29); // 35: released for a 1
        set(pindirs, 0).delay(31); // 65: released
    } // 97: the loop jump, 3 steps
}

#[fragment]
fn idle() {
    // The line high for at least 400 steps (here 14 x 33 + 2), after one RX
    // word.
    push();
    x = 13;
    for _ in 0..=x {
        nop().delay(31);
    }
}

#[program(
    out_count = 1,
    set_count = 1,
    shift(out_right = false, in_right = false),
    timing(steps = [10, 30, 35, 38, 42, 47, 50, 64, 65, 75, 79, 200], after_wait = [38, 50], data_dependent),
)]
fn adb_host() {
    'transaction: loop {
        pull();
        // Attention: low for 800 steps.
        set(pindirs, 1).delay(15); // 0
        #[delay(15)]
        x = 23; // 16
        for _ in 0..=x {
            nop().delay(30); // 32 + 32 n
        }
        // Sync: high for 65 steps.
        set(pindirs, 0).delay(31); // 800
        nop().delay(31); // 832
        y = 8; // 864, first command bit at 865
        'talk: {
            loop {
                cells();
                // S = the end of the last stop bit's low part; now S + 35.
                shift_out(y, 1); // S + 35: 1 for a Listen (and after its data)
                if y == 0 {
                    break 'talk; // S + 36
                }
                if x != 0 {
                    // A Listen's data sent: one RX word (0).
                    idle();
                    continue 'transaction;
                }
                // A Listen's command sent: its start bit at S + 200.
                nop().delay(31); // S + 38
                nop().delay(31);
                nop().delay(31);
                nop().delay(31);
                #[delay(15)]
                x = 1; // S + 166
                #[delay(16)]
                y = 17; // S + 182, then the loop jump at S + 199
            }
        }
        // Talk: poll for the device's start bit every 10 steps, 31 times.
        y = 31; // S + 37
        nop();
        nop();
        nop();
        'found: {
            loop {
                if !dec(y) {
                    break 'found;
                }
                if !jmp_pin().delay(8) {
                    break;
                }
            }
            // The start bit is low: mark the answer, then wait for the end
            // of its low part.
            x = 1;
            isr = x;
            wait(pin(0) == 1);
            y = 16;
            for _ in 0..=y {
                wait(pin(0) == 0).delay(31); // a falling edge: w
                nop().delay(17); // w + 32
                shift_in(pins, 1); // w + 50: still low for a 0
                wait(pin(0) == 1);
            }
        }
        // No device answered (ISR 0), or its 17 bits.
        idle();
    }
}

/// The program, built.
pub fn program() -> Program {
    adb_host()
}

/// The line released, its output value 0.
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}

/// The directions of the command cells: the 8 bits of `command`, then the
/// stop bit 0 (direction 1 where a bit is 0).
fn command_cells(command: u8) -> u32 {
    u32::from(!command) << 1 | 1
}

/// The word of a Talk transaction with command byte `command`.
pub fn talk(command: u8) -> Vec<u32> {
    vec![command_cells(command) << 23]
}

/// The word of a Listen transaction with command byte `command`, then
/// `data`.
pub fn listen(command: u8, data: u16) -> Vec<u32> {
    // Start bit 1 (released), the data, stop bit 0 (low).
    let cells = u32::from(!data) << 1 | 1;
    vec![command_cells(command) << 23 | 1 << 22 | cells << 4 | 1 << 3]
}

/// The device's 16 bits from the RX word of a Talk, or `None` if no device
/// answered.
pub fn answer(rx: &[u32]) -> Option<u16> {
    rx.iter().find(|&&word| word >> 17 & 1 == 1).map(|&word| (word >> 1) as u16)
}
