//! I2C (also SMBus, PMBus): a controller (master) on one state machine, and a
//! target (slave) on two.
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
    shift(autopush, in_right = false, out_right = false, push_threshold = 9)
, timing(steps = [quarter, quarter + 3, quarter + 4, quarter + 6, quarter + 7, quarter + 9, quarter + 10], after_wait = [quarter]))]
pub fn controller(quarter: u8) {
    assert!(
        (1..=32).contains(&quarter),
        "i2c::controller: quarter of 1 to 32 steps"
    );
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
/// On a START it raises IRQ flag `start_irq` for the [`target`]; on a STOP
/// it raises `stop_irq`, which the host can watch to know that a
/// transaction is over.
#[program(timing(steps = [1], after_wait = [1]))]
pub fn monitor(start_irq: u8, stop_irq: u8) {
    loop {
        wait(pin(0) == 0); // SDA falls...
        if jmp_pin() {
            irq_set(start_irq); // ...while SCL is high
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

/// `Y = value` (0 to 255), from ISR, which it clears.
#[fragment]
fn load_y(value: u8) {
    if value < 32 {
        y = value;
    } else {
        isr = null;
        x = value >> 5;
        shift_in(x, 3);
        x = value & 31;
        shift_in(x, 5);
        y = isr;
    }
}

/// Where the read half of [`target`] starts: page 1, which the write half
/// runs into.
const READ: u8 = 32;

/// Target (slave) with the 7-bit address `address`: SET and OUT are SDA (one
/// pin), IN starts at SDA, and `jmp_pin` tests IRQ flag `start_irq` of the
/// [`monitor`], which runs on a second state machine.
///
/// For a write to its address, the program acknowledges the address and
/// each byte and returns the bytes, one per word; the monitor's STOP flag
/// tells the host when the transaction ends. A START seen between two bits
/// (a repeated START, or a STOP and a new START) means an address byte
/// follows, which is checked again. For a read, it sends the bytes the host
/// queued, one per word in bits 7 to 0, until the controller does not
/// acknowledge one. The program holds no clock: the host keeps the RX FIFO
/// from filling up and queues each byte to read before the controller asks
/// for it.
///
/// Page 0 has the address check and the write half; a read match runs on
/// into page 1 (`place`), and the read half returns to address 0 with
/// `mov pc, null`. Load it at address 0.
#[program(set_count = 1, out_count = 1, jmp_irq = start_irq, shift(in_right = false, out_right = false), timing(steps = [1, 2, 6], after_wait = [1, 2, 6], computed_jump))]
pub fn target(address: u8, start_irq: u8) {
    assert!(address < 128, "i2c::target: 7-bit address");
    // Page 0, until a read for this target: then run on into page 1.
    while {
        load_y(address << 1); // the address byte of a write
        wait(irq(start_irq));
        'frame: loop {
            receive_byte();
            x = isr;
            if x != y {
                break 'frame; // a read, another target, or nothing
            }
            loop {
                acknowledge();
                set(pindirs, 0);
                isr = null;
                x = 7;
                for _ in 0..=x {
                    wait(pin(1) == 0);
                    if jmp_pin() {
                        // A START (repeated, or after a STOP): an address
                        // byte follows.
                        continue 'frame;
                    }
                    wait(pin(1) == 1);
                    shift_in(pins, 1);
                }
                push();
            }
        }
        if dec(x) {} // a read is the write address + 1
        x != y
    } {}
    place(READ);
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
        isr = null;
        shift_in(pins, 1);
        x = isr;
        wait(pin(1) == 0);
        if x != 0 {
            break; // NACK: the read is over
        }
    }
    pc = null;
}
