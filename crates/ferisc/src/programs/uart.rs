//! 8N1 UART: one start bit, 8 data bits least significant first, one stop bit.

use crate::prelude::*;

/// Step rate for `baud` with `steps_per_bit` steps per bit, for
/// [`Program::registers_at`](crate::Program::registers_at). With the
/// fractional divider a step is right to 1/512 of a clock, so any common
/// baud rate comes out within a few tens of ppm, far inside what UARTs
/// accept (about 2 %): 115,200 baud at 8 steps per bit is `CLKDIV`
/// 0x001B0040 at 60 MHz (65.105 clocks a step, -20 ppm; `CLKDIV` 64 alone
/// gives +0.16 %).
pub const fn step_hz(baud: u64, steps_per_bit: u8) -> u64 {
    baud * steps_per_bit as u64
}

/// Transmitter, `steps_per_bit` steps per bit (2 to 33).
///
/// TX is the OUT and SET pin. The host pushes one byte per word; drive the
/// line high (`instr!(set(pins, 1))`) before enabling.
#[program(out_count = 1, set_count = 1)]
pub fn tx(steps_per_bit: u8) {
    assert!(
        (2..=33).contains(&steps_per_bit),
        "uart::tx: 2 to 33 steps per bit"
    );
    let hold = steps_per_bit - 2;
    loop {
        pull();
        // Start bit: this instruction, its delay, and `x = 7`.
        set(pins, 0).delay(hold);
        x = 7;
        for _ in 0..=x {
            shift_out(pins, 1).delay(hold);
        }
        // Stop bit: at least this instruction, its delay, and the `pull`.
        set(pins, 1).delay(hold);
    }
}

/// Receiver, `steps_per_bit` steps per bit (even, 4 to 22).
///
/// RX is the first IN pin and must also be the `jmp_pin`. Bytes arrive in the
/// top 8 bits of each word (right shift). A missing stop bit raises IRQ
/// `framing_error_irq` and drops the byte.
#[program]
pub fn rx(steps_per_bit: u8, framing_error_irq: u8) {
    assert!(
        steps_per_bit.is_multiple_of(2) && (4..=22).contains(&steps_per_bit),
        "uart::rx: even, 4 to 22 steps per bit"
    );
    loop {
        wait(pin(0) == 0);
        // From the start edge to the middle of bit 0: one and a half bits.
        #[delay(steps_per_bit + steps_per_bit / 2 - 2)]
        x = 7;
        #[delay(steps_per_bit - 2)]
        for _ in 0..=x {
            shift_in(pins, 1);
        }
        if jmp_pin() {
            push();
        } else {
            irq_set(framing_error_irq);
            wait(pin(0) == 1);
        }
    }
}
