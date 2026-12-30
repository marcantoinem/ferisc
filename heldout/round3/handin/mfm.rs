//! mfm: MFM floppy write data (see TASKS.md).
//!
//! Write data is the side-set pin, GPIO 8 (output only, low at reset).
//! Steps are 1/12 us (`CLKDIV` 4: 5 clocks at 60 MHz), so a cell is 12
//! steps and a pulse 3 steps (250 ns), all on an exact grid.
//!
//! The previous data bit lives in Y (1 or 0). The low part of every data
//! cell fetches the next data bit into X and picks the next bit's block:
//! `01` (X = 1), `00` (X = 0, Y = 1) or `10` (X = 0, Y = 0). At the end of
//! a host word it takes the next word, or the gap byte 0x4E kept in ISR
//! when the TX FIFO is empty (`pull noblock` then loads X). A word with
//! bit 8 set runs the fixed 16 cells of 0x4489 instead of a byte.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// The CLKDIV register of the state machine: whole cycles in bits 15:0,
/// fraction (1/256) in bits 23:16 (docs/architecture.md, "clock divider").
/// 4: one step every 5 clocks, 12 steps per 1 us cell.
pub const CLKDIV: u32 = 4;

/// The pin bases of the state machine: the side-set pin is GPIO 8.
pub fn pins() -> Pins {
    Pins {
        side_base: 8,
        out_base: 8,
        set_base: 8,
        in_base: 0,
        jmp_pin: 0,
    }
}

/// MFM writer. 12 steps per cell, pulses of 3 steps.
#[program(
    side_set = 1,
    shift(in_right = false, out_right = false),
    timing(steps = [3, 9, 21, 33, 45], data_dependent)
)]
pub fn mfm_writer() {
    // Idle (line low) until the host queues its first word. Y = 0 then
    // (the TX FIFO is not empty): the first bit is coded after a 0.
    nop().side(0);
    #[side(0)]
    loop {
        #[side(0)]
        y = status;
        if (y == 0).side(0) {
            break;
        }
    }
    // Each pass starts 3 steps into a data cell (after its pulse, if any).
    loop {
        'fetch: {
            'next_bit: {
                if (!osr_empty()).side(0) {
                    break 'next_bit;
                }
                // End of a word: the next one, or the gap byte from ISR.
                #[side(0)]
                x = isr;
                pull().noblock().side(0);
                shift_out(null, 23).side(0);
                shift_out(x, 1).side(0); // bit 8: sync mark
                if (x == 0).side(0) {
                    break 'fetch;
                }
                // Sync: cells 0x4489, 0 1 0 0 0 1 0 0 1 0 0 0 1 0 0 1. The
                // first one starts 4 steps from here, at the next cell.
                shift_out(null, 8).side(0).delay(12); // drop the byte bits
                #[side(0)]
                x = 1;
                #[side(0)]
                y = 1; // the last data bit of the mark is a 1
                #[side(0)]
                for _ in 0..=x {
                    nop().side(1).delay(2); // cell 2 / 9
                    nop().side(0).delay(15);
                    nop().side(0).delay(15);
                    nop().side(0).delay(12);
                    nop().side(1).delay(2); // cell 6 / 13
                    nop().side(0).delay(15);
                    nop().side(0).delay(15);
                }
                // Cell 16, then the next bit as after any 1.
                #[side(1)]
                #[delay(2)]
                continue;
            }
            // Within a word: as long as the word boundary above.
            nop().side(0).delay(4);
        }
        shift_out(x, 1).side(0);
        if (x == 0).side(0) {
            if (y == 0).side(0) {
                // 10: clock pulse, data 0.
                #[side(1)]
                #[delay(2)]
                y = 0;
                nop().side(0).delay(11);
            } else {
                // 00
                #[side(0)]
                #[delay(13)]
                y = 0;
                #[side(0)]
                continue;
            }
        } else {
            // 01: clock 0, data pulse.
            #[side(0)]
            #[delay(12)]
            y = 1;
            #[side(1)]
            #[delay(2)]
            continue;
        }
    }
}

/// The program, built.
pub fn program() -> Program {
    mfm_writer()
}

/// Run with EXEC before enabling: ISR = 0x4E, the gap byte (ISR shifts
/// left: `in x, 5` of 01001, then `in x, 3` of 110).
pub fn init() -> Vec<u16> {
    vec![
        instr!(set(x, 9)),
        instr!(shift_in(x, 5)),
        instr!(set(x, 14)),
        instr!(shift_in(x, 3)),
    ]
}
