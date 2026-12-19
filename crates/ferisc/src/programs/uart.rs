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
#[program(out_count = 1, set_count = 1, timing(steps = [steps_per_bit]))]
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
#[program(timing(steps = [steps_per_bit, 3 * steps_per_bit / 2], after_wait = [3 * steps_per_bit / 2]))]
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

/// Transmitter of frames of `data_bits` bits (1 to 32, least significant
/// first) and 1 or 2 stop bits, `steps_per_bit` steps per bit (2 to 33).
/// For a parity bit, send one more data bit: [`with_parity`] adds it
/// (7E1 is `data_bits` 8 with even parity over 7 bits; 8E1 and Modbus RTU
/// are 9; 9-bit multiprocessor mode is 9). Pins as for [`tx`].
#[program(out_count = 1, set_count = 1, timing(steps = [steps_per_bit, stop_bits * steps_per_bit]))]
pub fn tx_frame(steps_per_bit: u8, data_bits: u8, stop_bits: u8) {
    assert!((2..=33).contains(&steps_per_bit), "uart::tx_frame: 2 to 33 steps per bit");
    assert!((1..=32).contains(&data_bits), "uart::tx_frame: 1 to 32 data bits");
    assert!((1..=2).contains(&stop_bits), "uart::tx_frame: 1 or 2 stop bits");
    let hold = steps_per_bit - 2;
    loop {
        pull();
        set(pins, 0).delay(hold);
        x = data_bits - 1;
        for _ in 0..=x {
            shift_out(pins, 1).delay(hold);
        }
        set(pins, 1).delay(hold);
        if stop_bits == 2 {
            nop().delay(steps_per_bit - 1);
        }
    }
}

/// Receiver of frames of `data_bits` bits (1 to 32), `steps_per_bit` steps
/// per bit (even, 4 to 22). The bits arrive at the top of each word: shift
/// it right by `32 - data_bits`. Pins and framing errors as for [`rx`].
#[program(timing(steps = [steps_per_bit, 3 * steps_per_bit / 2], after_wait = [3 * steps_per_bit / 2]))]
pub fn rx_frame(steps_per_bit: u8, data_bits: u8, framing_error_irq: u8) {
    assert!(
        steps_per_bit.is_multiple_of(2) && (4..=22).contains(&steps_per_bit),
        "uart::rx_frame: even, 4 to 22 steps per bit"
    );
    assert!((1..=32).contains(&data_bits), "uart::rx_frame: 1 to 32 data bits");
    loop {
        wait(pin(0) == 0);
        #[delay(steps_per_bit + steps_per_bit / 2 - 2)]
        x = data_bits - 1;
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

/// Parity of a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parity {
    /// The data and parity bits hold an even number of ones.
    Even,
    /// An odd number.
    Odd,
}

/// `value` (its low `bits` bits) with a parity bit above them.
pub const fn with_parity(value: u32, bits: u8, parity: Parity) -> u32 {
    let data = value & ((1u64 << bits) - 1) as u32;
    let ones = data.count_ones() & 1;
    let bit = match parity {
        Parity::Even => ones,
        Parity::Odd => ones ^ 1,
    };
    data | bit << bits
}

/// Checks and drops the parity bit of a frame of `bits` data bits plus
/// parity, as [`rx_frame`] returns it already shifted down.
pub const fn check_parity(frame: u32, bits: u8, parity: Parity) -> Option<u32> {
    let data = frame & ((1u64 << bits) - 1) as u32;
    if with_parity(data, bits, parity) == frame & ((1u64 << (bits + 1)) - 1) as u32 {
        Some(data)
    } else {
        None
    }
}
