//! Programs on the clock the four state machines share: timestamps of
//! edges, and outputs at a set time.
//!
//! The clock counts system clock cycles since reset (16.7 ns at 60 MHz),
//! modulo 2^32, whatever `CLKDIV`; the host reads it at `TIME` (0x4E). A
//! time the host gives is absolute, up to 2^31 cycles ahead (35 s at
//! 60 MHz). With `CLKDIV` 0 a wait for a time completes in the very cycle
//! the clock reaches it; with a divider, on the first step from then on
//! (within one step). A time that is already
//! past when the program reaches it is acted on at once, and sets the late
//! flag of the state machine, `FDEBUG[4 + sm]`, so a missed time never goes
//! unnoticed.
//!
//! With `CLKDIV` 0, the first pin write after the wait reaches the pad two
//! cycles after the time (one step, then the pad register); a timestamp is
//! taken a fixed number of cycles after the edge on the pad (the input
//! synchroniser and the steps of the program). Both delays are the same for
//! every word, so differences between times are exact to the cycle.

use crate::prelude::*;

/// Timestamps of every edge of the IN pin: one word per edge, the clock
/// when it was seen. The words alternate rising and falling, from the first
/// rising edge (if the pin is high when the program starts, the first word
/// is that moment). An edge needs 3 steps to be taken, so pulses down to 3
/// cycles wide are stamped with `CLKDIV` 0; while the RX FIFO is full the
/// program stalls, edges are missed and `FDEBUG[8 + sm]` says so.
///
/// A logic analyser that sends times, not samples: the SPI link carries one
/// word per edge, however fast the edges, and two state machines running
/// it on two pins give times on one clock. Pulse widths, periods, the delay
/// between a stimulus and its answer, jitter.
#[program(timing(steps = [], after_wait = []))]
pub fn stamp_edges() {
    loop {
        wait(pin(0) == 1);
        isr = time;
        push();
        wait(pin(0) == 0);
        isr = time;
        push();
    }
}

/// A pulse of `width` steps (1 to 32) on the SET pin at each time the host
/// queues. Trigger a camera, a sensor or a scope at a set cycle, fire
/// several state machines at once (queue the same time to each), or
/// measure an answer with [`stamp_edges`] on the same clock.
#[program(set_count = 1, timing(steps = [1, width], after_wait = [1]))]
pub fn pulse_at(width: u8) {
    assert!((1..=32).contains(&width), "timed::pulse_at: 1 to 32 steps");
    loop {
        pull();
        y = osr;
        wait(deadline());
        set(pins, 1).delay(width - 1);
        set(pins, 0);
    }
}

/// Pins set at a time: the host queues pairs of words, a time and the
/// values of the `count` OUT pins (1 to 16), which take them at that time
/// and keep them. A pattern generator on an exact schedule: chip selects,
/// enables, a waveform of any timing, events in step on several state
/// machines.
#[program(out_count = count, timing(steps = [1], after_wait = [1]))]
pub fn pins_at(count: u8) {
    assert!((1..=16).contains(&count), "timed::pins_at: 1 to 16 pins");
    loop {
        pull();
        y = osr;
        pull();
        wait(deadline());
        shift_out(pins, count);
    }
}

/// UART bytes (8N1, `steps_per_bit` steps per bit, 2 to 33) that each
/// start at a set time: the host queues pairs of words, the time of the
/// start bit's falling edge and the byte. With a divider for a common baud
/// rate ([`uart::step_hz`](super::uart::step_hz)) the start bit begins on the
/// first step from that time, so within one step (1/8 bit at 8 steps per
/// bit). The stop bit lasts until the next time. TX is the OUT and SET pin; drive the line high
/// (`instr!(set(pins, 1))`) before enabling. Bus schedules (time slots),
/// replies at an exact delay, two buses started with a known offset.
#[program(out_count = 1, set_count = 1, timing(steps = [1, steps_per_bit], after_wait = [1]))]
pub fn uart_tx_at(steps_per_bit: u8) {
    assert!(
        (2..=33).contains(&steps_per_bit),
        "timed::uart_tx_at: 2 to 33 steps per bit"
    );
    let hold = steps_per_bit - 2;
    loop {
        pull();
        y = osr;
        pull();
        wait(deadline());
        // Start bit: this instruction, its delay, and `x = 7`.
        set(pins, 0).delay(hold);
        x = 7;
        for _ in 0..=x {
            shift_out(pins, 1).delay(hold);
        }
        // Stop bit: at least this instruction, its delay, the two `pull`s
        // and the `mov`.
        set(pins, 1).delay(hold);
    }
}
