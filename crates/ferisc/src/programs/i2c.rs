//! I2C (also SMBus, PMBus): a controller (master) on one state machine, and a
//! target (slave) on three.
//!
//! Both lines are open drain, so they must sit on the bidirectional GPIOs 0
//! to 7, with pull-up resistors on the board. The programs drive a line low
//! by turning its direction to output, with the output value left at 0, and
//! release it by turning it back to input: before enabling, the host runs
//! `set(pins, 0)` and `set(pindirs, 0)` on each state machine that drives the
//! bus. SCL is the GPIO right after SDA, and IN starts at SDA, so `pin(0)` is
//! SDA and `pin(1)` is SCL.

use crate::prelude::*;

/// SET values for `(SDA, SCL)` as pin directions: a 1 pulls the line low.
const RELEASED: u8 = 0b00;
const SDA_LOW: u8 = 0b01;
const SCL_LOW: u8 = 0b10;
const BOTH_LOW: u8 = 0b11;

/// One bit cycle of the controller, SDA set while SCL is low: `low` is the
/// SET value with SCL low, `high` the same SDA with SCL released.
#[fragment]
fn clock_bit(low: u8, high: u8, hold: u8) {
    set(pindirs, low).delay(hold);
    set(pindirs, high);
    wait(pin(1) == 1).delay(hold); // the target may stretch the clock
    shift_in(pins, 1).delay(hold); // SDA in the middle of the high phase
    set(pindirs, low).delay(hold);
}

/// Controller (master): SET is SDA and SCL (`set_count = 2`), IN starts at
/// SDA. It supports clock stretching and repeated START.
///
/// A bit takes about `4 × quarter + 4` steps (`quarter` 1 to 32): 100 kHz
/// with `CLKDIV` 59 (1 MHz steps) and `quarter` 2, 400 kHz with `CLKDIV` 14
/// and `quarter` 2.
///
/// The host queues one word per byte, built with [`word`] (or [`write`]
/// and [`read`]): an optional START before it, nine bits on SDA, an optional
/// STOP after it. Nine bits cover both directions: a written byte is the
/// byte and a released ACK bit, a read byte is eight released bits and the
/// controller's ACK (0) or NACK (1). One word comes back per byte: the nine
/// levels SDA had at the rising edges of SCL. For a write, bit 0 is the
/// target's ACK (0 when acknowledged) and bits 8 to 1 the byte read back,
/// which differ from the one sent if another controller won the bus; for a
/// read, bits 8 to 1 are the byte.
#[program(
    set_count = 2,
    shift(autopush, in_right = false, out_right = false, push_threshold = 9),
)]
pub fn controller(quarter: u8) {
    assert!((1..=32).contains(&quarter), "i2c::controller: quarter of 1 to 32 steps");
    let hold = quarter - 1;
    loop {
        pull();
        shift_out(x, 1);
        if x != 0 {
            // START, or repeated START after a byte: SDA released while SCL
            // is low, SCL released, then SDA falls while SCL is high.
            set(pindirs, SCL_LOW).delay(hold);
            set(pindirs, RELEASED);
            wait(pin(1) == 1).delay(hold);
            set(pindirs, SDA_LOW).delay(hold);
            set(pindirs, BOTH_LOW).delay(hold);
        }
        y = 8;
        for _ in 0..=y {
            shift_out(x, 1);
            if x != 0 {
                clock_bit(SCL_LOW, RELEASED, hold);
            } else {
                clock_bit(BOTH_LOW, SDA_LOW, hold);
            }
        }
        shift_out(x, 1);
        if x != 0 {
            // STOP: SDA low while SCL is low, SCL released, then SDA rises.
            set(pindirs, BOTH_LOW).delay(hold);
            set(pindirs, SDA_LOW);
            wait(pin(1) == 1).delay(hold);
            set(pindirs, RELEASED).delay(hold);
        }
    }
}

/// A controller word: START before the byte if `start`, the nine SDA bits
/// `bits` (the byte, then the ACK bit), STOP after it if `stop`.
pub const fn word(start: bool, bits: u16, stop: bool) -> u32 {
    (start as u32) << 31 | (bits as u32 & 0x1FF) << 22 | (stop as u32) << 21
}

/// A controller word that writes `byte`, for example the address byte
/// `address << 1 | read`.
pub const fn write(start: bool, byte: u8, stop: bool) -> u32 {
    word(start, (byte as u16) << 1 | 1, stop)
}

/// A controller word that reads a byte, acknowledged unless it is the
/// `last` one.
pub const fn read(last: bool, stop: bool) -> u32 {
    word(false, 0x1FE | last as u16, stop)
}

/// START and STOP detector for the target: IN starts at SDA, `jmp_pin` is
/// SCL. Runs at full speed or close to it (`CLKDIV` up to a few tens).
///
/// On a START it raises IRQ flags `start_irq` and `start_irq + 1`, one for
/// each half of the target; on a STOP it raises `stop_irq`, which the host
/// can watch to know that a transaction is over.
#[program]
pub fn monitor(start_irq: u8, stop_irq: u8) {
    assert!(start_irq < 7, "i2c::monitor: start_irq is 0 to 6");
    loop {
        wait(pin(0) == 0); // SDA falls...
        if jmp_pin() {
            // ...while SCL is high
            irq_set(start_irq);
            irq_set(start_irq + 1);
        }
        wait(pin(0) == 1); // SDA rises...
        if jmp_pin() {
            irq_set(stop_irq);
        }
    }
}

/// Eight bits from the controller into ISR, each sampled on a rising edge
/// of SCL.
#[fragment]
fn receive_byte() {
    isr = null;
    x = 7;
    for _ in 0..=x {
        wait(pin(1) == 0);
        wait(pin(1) == 1);
        shift_in(pins, 1);
    }
}

/// Drives the ACK bit: SDA low from the falling edge of SCL after the
/// eighth bit to the falling edge after the ninth.
#[fragment]
fn acknowledge() {
    wait(pin(1) == 0);
    set(pindirs, 1);
    wait(pin(1) == 1);
    wait(pin(1) == 0);
}

/// `Y = address << 1 | read`, from the 7-bit address the host queues first.
#[fragment]
fn load_address(read: u8) {
    pull();
    shift_in(osr, 7);
    y = read;
    shift_in(y, 1);
    y = isr;
}

/// Target, write half: takes the bytes a controller writes to the target.
/// SET is SDA (one pin), IN starts at SDA, `jmp_pin` tests IRQ flag
/// `start_irq` of the [`monitor`].
///
/// The host first queues the 7-bit address of the target. For every write
/// transaction to that address, the program acknowledges the address and
/// each byte and returns the bytes, one per word. It holds no clock, so the
/// host must keep the RX FIFO from filling up (8 bytes on SM0 and SM1);
/// the monitor's STOP flag tells when a transaction ends. After a repeated
/// START, the address is checked again.
#[program(set_count = 1, jmp_irq = start_irq, shift(in_right = false))]
pub fn target_write(start_irq: u8) {
    load_address(0);
    loop {
        wait(irq(start_irq));
        receive_byte();
        'address: loop {
            x = isr;
            if x != y {
                break 'address; // another target, or a read
            }
            loop {
                acknowledge();
                set(pindirs, 0);
                receive_byte();
                if jmp_pin() {
                    continue 'address; // repeated START: that was an address
                }
                push();
            }
        }
    }
}

/// Target, read half: sends the bytes a controller reads from the target.
/// SET and OUT are SDA (one pin), IN starts at SDA, `jmp_pin` is SDA, and it waits
/// for IRQ flag `start_irq` of the [`monitor`] (its `start_irq + 1`).
///
/// The host first queues the 7-bit address of the target, then the bytes to
/// send, one per word in bits 7 to 0. The next byte must be queued before
/// the controller reads it: the program holds no clock, and sends from the
/// TX FIFO as soon as the previous byte is acknowledged. A read ends when
/// the controller does not acknowledge a byte.
#[program(set_count = 1, out_count = 1, shift(in_right = false, out_right = false))]
pub fn target_read(start_irq: u8) {
    load_address(1);
    loop {
        wait(irq(start_irq));
        receive_byte();
        x = isr;
        if x != y {
            continue; // another target, or a write
        }
        acknowledge();
        loop {
            pull();
            osr = !osr; // a 1 releases SDA: direction 0
            shift_out(null, 24);
            x = 7;
            for _ in 0..=x {
                shift_out(pindirs, 1);
                wait(pin(1) == 1);
                wait(pin(1) == 0);
            }
            set(pindirs, 0); // release SDA for the controller's ACK
            wait(pin(1) == 1);
            if jmp_pin() {
                break; // NACK: the read is over
            }
            wait(pin(1) == 0);
        }
    }
}
