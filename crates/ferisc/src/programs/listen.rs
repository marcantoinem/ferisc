//! Passive listeners: programs that watch a bus and never drive it, for the
//! host that identifies an unknown bus (`host/identify.py`,
//! docs/identify.md). They have no OUT, SET or side-set pin.
//!
//! The pins of a bus can be wired in any order: IN starts at one of them,
//! `jmp_pin` is another, and a third one is an offset from the IN base,
//! modulo 16 (the parameters `scl`, `sck`, `cs`).
//!
//! Three listeners exist elsewhere: [`ps2::rx`](super::ps2::rx),
//! [`nec::rx`](super::nec::rx) and the pair [`usb::rx`](super::usb::rx),
//! [`usb::half_duplex`](super::usb::half_duplex) (with an empty TX FIFO).
//! [`pulse::levels`](super::pulse::levels) measures one line.

use crate::prelude::*;

/// Makes a FIFO longer: passes on every word of the RX FIFO of state
/// machine `source` (FIFO link), in order. A chain 0, 1, 2, 3 of a listener
/// and three relays holds 56 words before the listener stalls, instead of
/// 8: the host may come 7 times later.
#[program(shift(tx_link = source), timing(steps = []))]
pub fn relay(source: u8) {
    assert!(source <= 3, "listen::relay: state machine 0 to 3");
    loop {
        pull();
        isr = osr;
        push();
    }
}

/// Records the levels of the 8 GPIOs from the IN base each time a GPIO
/// changes: 4 states to a word, the first in the low byte. It says in which
/// order the lines move, not when. Changes 4 steps apart or more are all
/// seen (67 ns at `CLKDIV` 0); of closer ones, the state after the last.
/// It compares the 16 inputs: a change of another GPIO repeats the state.
/// The state at the start is recorded first, unless it is 0.
#[program(shift(autopush, in_right = true, push_threshold = 32), timing(steps = [3, 4]))]
pub fn changes() {
    loop {
        loop {
            x = pins;
            if x != y {
                break;
            }
        }
        shift_in(x, 8);
        y = x;
    }
}

/// UART receiver that starts between two frames: frames of `data_bits` bits
/// (7 to 9, parity included), 8 steps per bit. IN and `jmp_pin` are the
/// line. It waits until the line has been high for 12 bits, then returns
/// each frame at the top of a word, like
/// [`uart::rx_frame`](super::uart::rx_frame). A missing stop bit raises IRQ
/// flag `framing_error_irq`, and the program waits for an idle line again.
#[program(timing(steps = [2, 3, 4, 8, 12], after_wait = [12]))]
pub fn uart(data_bits: u8, framing_error_irq: u8) {
    assert!((7..=9).contains(&data_bits), "listen::uart: frames of 7 to 9 bits");
    loop {
        'busy: loop {
            x = 31;
            for _ in 0..=x {
                if !jmp_pin() {
                    continue 'busy;
                }
            }
            break;
        }
        loop {
            wait(pin(0) == 0);
            #[delay(10)]
            x = data_bits - 1;
            #[delay(6)]
            for _ in 0..=x {
                shift_in(pins, 1);
            }
            if !jmp_pin() {
                break;
            }
            push();
        }
        irq_set(framing_error_irq);
    }
}

/// I2C listener: every byte of every transaction, whoever sends it. IN is
/// SDA, SCL is `scl` GPIOs further, and `jmp_pin` tests flag `start_irq` of
/// [`i2c::monitor`](super::i2c::monitor), which runs on another state
/// machine.
///
/// One word per byte: bits 8 to 1 the byte, bit 0 its ACK bit (0 when
/// acknowledged), bit 9 set on the first byte after a START, the address
/// byte. Words before the first one with bit 9 set are of a transaction
/// already under way: drop them.
#[program(jmp_irq = start_irq, shift(in_right = false), timing(steps = [1], after_wait = [1]))]
pub fn i2c(scl: u8, start_irq: u8) {
    assert!((1..=15).contains(&scl), "listen::i2c: SCL 1 to 15 GPIOs after SDA");
    loop {
        'byte: loop {
            y = 8;
            for _ in 0..=y {
                wait(pin(scl) == 1);
                shift_in(pins, 1);
                wait(pin(scl) == 0);
                if jmp_pin() {
                    // SDA fell while SCL was high: that was no bit but a
                    // START (or the idle bus before it). Start over.
                    x = 1;
                    isr = x;
                    continue 'byte;
                }
            }
            break;
        }
        push();
    }
}

/// SPI listener for one data line, MOSI or MISO: IN is the line, SCK and CS
/// (active low) are `sck` and `cs` GPIOs further, and `jmp_pin` is CS. It
/// samples when SCK rises (`rising`: modes 0 and 3) or falls (modes 1 and
/// 2), ignores SCK while CS is high, and starts at the first time CS is
/// high. 32 bits per word, first bit at the top, across transfers:
/// [`spi_frames`] says where they end. SCK up to clk / 15 (4 MHz).
#[program(shift(autopush, in_right = false, push_threshold = 32), timing(steps = [1], after_wait = [1]))]
pub fn spi(rising: bool, sck: u8, cs: u8) {
    assert!((1..=15).contains(&sck) && (1..=15).contains(&cs), "listen::spi: SCK and CS 1 to 15 GPIOs after the data line");
    wait(pin(cs) == 1);
    loop {
        if rising {
            wait(pin(sck) == 0);
            wait(pin(sck) == 1);
        } else {
            wait(pin(sck) == 1);
            wait(pin(sck) == 0);
        }
        if jmp_pin() {
            continue;
        }
        shift_in(pins, 1);
    }
}

/// Length of SPI transfers: one word each time CS (`jmp_pin`, active low)
/// goes high, the number of SCK pulses (IN) while it was low. SCK rests at
/// `idle_high` (CPOL); a pulse counts when it ends, so that the first one
/// may start as soon as CS falls. Starts at the first time CS is high. SCK
/// phases of 7 steps or more.
#[program(timing(steps = [1, 2, 3, 4, 5, 6, 7]))]
pub fn spi_frames(idle_high: bool) {
    loop {
        if jmp_pin() {
            break;
        }
    }
    loop {
        loop {
            if !jmp_pin() {
                break;
            }
        }
        x = !null;
        'transfer: loop {
            for level in [!idle_high, idle_high] {
                loop {
                    isr = null;
                    shift_in(pins, 1);
                    y = isr;
                    if level {
                        if y != 0 {
                            break;
                        }
                    } else {
                        if y == 0 {
                            break;
                        }
                    }
                    if jmp_pin() {
                        break 'transfer;
                    }
                }
            }
            if dec(x) {}
        }
        isr = !x;
        push();
    }
}

/// 1-Wire listener (standard speed): IN and `jmp_pin` are the bus, steps of
/// 0.25 us (`CLKDIV` 14 at 60 MHz), so that it is ready for the next slot 2
/// us after the bus rises. One word per time slot: the bit, read 15 us after
/// the bus falls, or 2 for a reset pulse (low for more than 330 us). The presence pulse after a reset reads as a 0; with no device there
/// is none.
#[program(timing(steps = [3, 4, 5, 60], after_wait = [60]))]
pub fn onewire() {
    loop {
        wait(pin(0) == 0).delay(31);
        nop().delay(27);
        'slot: {
            if jmp_pin() {
                x = 1;
                break 'slot;
            }
            y = 12;
            for _ in 0..=y {
                x = 31;
                for _ in 0..=x {
                    if jmp_pin() {
                        x = 0;
                        break 'slot;
                    }
                }
            }
            x = 2;
            wait(pin(0) == 1);
        }
        isr = x;
        push();
    }
}

/// CAN listener, 10 steps per bit: IN is the RX pin of a transceiver. It
/// returns every bit from start of frame, destuffed, until six equal levels
/// in a row: the end of frame, or an error frame. Unlike
/// [`can::rx`](super::can::rx) it takes any frame (base or extended, data
/// or remote), checks nothing and never acknowledges: the host does the CRC.
///
/// 32 bits per word, first bit at the top, then a word with the remaining
/// bits at the bottom, then a word `n`. The frame is the first `n` bits; one
/// more follows them, the stuff bit that was wrong. The count is the word
/// at index `(n + 1) / 32 + 1` of the frame. Runs on state machine `sm`,
/// whose line coder raises IRQ flag `4 + sm`.
#[program(
    jmp_irq = 4 + sm,
    shift(autopush, in_right = false, push_threshold = 32),
    coder(rx, resync, stuff_len = 5, bit_steps = 10),
    timing(steps = [1, 2, 4, 5], after_wait = [2]),
)]
pub fn can(sm: u8) {
    assert!(sm <= 3, "listen::can: state machine 0 to 3");
    loop {
        set(pins, 1); // recessive: the run starts over
        isr = null;
        wait(pin(0) == 0);
        x = !null;
        while {
            shift_in(pins, 1);
            if jmp_pin() {
                break;
            }
            dec(x)
        } {}
        push();
        isr = !x;
        push();
    }
}
