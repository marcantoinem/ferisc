//! cjtag: IEEE 1149.7 compact JTAG, OScan1 probe (see TASKS.md).
//!
//! TCKC on output GPIO 8 is the side-set pin. TMSC on GPIO 0 is open
//! drain: its output value stays 0 and the OUT / SET group (GPIO 0, one
//! pin) switches its direction (1 = drive low, 0 = release); the IN group
//! starts at GPIO 0.
//!
//! One step is 100 ns (CLKDIV 5: 6 system clocks). A TCKC cycle starts
//! with the falling edge (step 0). TMSC is driven at step 1 in the nTDI
//! and TMS cycles; in a TDO cycle it is released at step 0, together with
//! the falling edge, and sampled at step 6 (just before the rising edge);
//! TCKC rises at step 7 and the cycle ends at step 14 with the next
//! falling edge: 700 ns each half. TCKC idles high; TMSC only changes
//! while TCKC is low, except for the escape.
//!
//! Words (shifted out least significant bit first):
//! - bit 0 = 1: escape (6 TMSC edges with TCKC high), then 12 activation
//!   cycles whose TMSC directions are bits 12:1 (1 = drive low).
//! - bit 0 = 0: a scan of k JTAG cycles (1 to 13): bits 4:1 = k - 1, then
//!   per cycle two direction bits: nTDI (= TDI: drive low when TDI is 1)
//!   and TMS (= !TMS). The program pushes one RX word per scan word, the
//!   k TDO bits at its top (in_right): the i-th at bit 32 - k + i.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// The CLKDIV register of the state machine: whole cycles in bits 15:0,
/// fraction (1/256) in bits 23:16 (docs/architecture.md, "clock divider").
/// 5: one step every 6 clocks, 100 ns at 60 MHz.
pub const CLKDIV: u32 = 5;

/// JTAG cycles per scan word.
const PER_WORD: usize = 13;

/// Activation bits after the escape: OAC, EC, CP.
const ACTIVATION: [bool; 12] = [
    false, false, true, true, false, false, false, true, false, false, false, false,
];

/// cJTAG OScan1 probe, 100 ns steps.
#[program(
    side_set = 1,
    out_count = 1,
    set_count = 1,
    timing(steps = [1, 3, 4, 5, 6, 7, 8, 11, 12])
)]
fn cjtag_probe() {
    loop {
        pull().side(1);
        shift_out(y, 1).side(1);
        if (y != 0).side(1) {
            // Escape: TCKC high, six TMSC edges 500 ns apart.
            set(pindirs, 1).side(1).delay(4);
            set(pindirs, 0).side(1).delay(4);
            set(pindirs, 1).side(1).delay(4);
            set(pindirs, 0).side(1).delay(4);
            set(pindirs, 1).side(1).delay(4);
            set(pindirs, 0).side(1).delay(9);
            // Activation: 12 cycles, TMSC driven by us; TCKC falls 1.1 us
            // after the last edge.
            #[side(1)]
            x = 11;
            #[side(1)]
            for _ in 0..=x {
                nop().side(0); // t = 0: TCKC falls
                shift_out(pindirs, 1).side(0).delay(5); // t = 1: TMSC
                nop().side(1).delay(5); // t = 7: TCKC rises
            } // t = 13: jmp x--
        } else {
            shift_out(x, 4).side(1);
            #[side(1)]
            for _ in 0..=x {
                // nTDI
                nop().side(0); // t = 0
                shift_out(pindirs, 1).side(0).delay(5); // t = 1
                nop().side(1).delay(6); // t = 7
                // TMS
                nop().side(0); // t = 14
                shift_out(pindirs, 1).side(0).delay(5); // t = 15
                nop().side(1).delay(6); // t = 21
                // TDO: released on the very step of this falling edge (the
                // same clock as TCKC, so the probe never drives into the
                // TDO bit) until the next one; sampled just before the
                // rising edge.
                set(pindirs, 0).side(0).delay(5); // t = 28
                shift_in(pins, 1).side(0); // t = 34
                nop().side(1).delay(5); // t = 35
            } // t = 41: jmp x--, next falling edge at t = 42
            push().side(1);
        }
    }
}

/// The pin bases of the state machine.
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, side_base: 8, in_base: 0, jmp_pin: 0 }
}

/// The program, built.
pub fn program() -> Program {
    cjtag_probe()
}

/// Instructions the host runs with EXEC before enabling: TMSC's output
/// value 0 (it stays released, its direction being input) with TCKC high,
/// its idle level.
pub fn init() -> Vec<u16> {
    vec![instr!(side_set = 1; set(pins, 0).side(1))]
}

/// Escape and activation: one word.
pub fn activate() -> Vec<u32> {
    let mut w = 1u32;
    for (i, &bit) in ACTIVATION.iter().enumerate() {
        if !bit {
            w |= 1 << (1 + i); // drive TMSC low for a 0
        }
    }
    vec![w]
}

/// One JTAG cycle per (TMS, TDI) pair: one word per 13 pairs.
pub fn scan(pairs: &[(bool, bool)]) -> Vec<u32> {
    pairs
        .chunks(PER_WORD)
        .map(|chunk| {
            let mut w = ((chunk.len() as u32) - 1) << 1;
            for (i, &(tms, tdi)) in chunk.iter().enumerate() {
                // nTDI cycle: TMSC = !TDI, low (driven) when TDI is 1.
                if tdi {
                    w |= 1 << (5 + 2 * i);
                }
                // TMS cycle: TMSC = TMS, low (driven) when TMS is 0.
                if !tms {
                    w |= 1 << (6 + 2 * i);
                }
            }
            w
        })
        .collect()
}

/// The n TDO bits of a scan of n pairs, from the RX words it pushed.
pub fn tdo(rx: &[u32], n: usize) -> Vec<bool> {
    let mut bits = Vec::with_capacity(n);
    let mut left = n;
    for &w in rx {
        if left == 0 {
            break;
        }
        let k = left.min(PER_WORD);
        for i in 0..k {
            bits.push((w >> (32 - k + i)) & 1 != 0);
        }
        left -= k;
    }
    bits
}
