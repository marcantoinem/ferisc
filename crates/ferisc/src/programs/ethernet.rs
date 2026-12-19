//! 10BASE-T Ethernet (IEEE 802.3 clause 14): a transmitter with link pulses
//! and a receiver, on two state machines.
//!
//! Both run at full speed, `CLKDIV` 0 with a 60 MHz clock: a bit is 6 steps,
//! and the line coder works in half bits (Manchester, 3 steps).
//!
//! The line is a transformer-coupled pair on each side. The transmitter
//! drives TD+ and TD- from two GPIO outputs; the receiver reads one GPIO
//! input, the output of a comparator on RD+/RD- that reads 0 when the pair
//! is idle. Frames are sent and received from the destination address to
//! the end of the payload, bytes in order, each least significant bit first:
//! the FIFO words are those bytes in little-endian order. The programs add
//! the preamble and start frame delimiter; the transmitter adds the frame
//! check sequence, and the receiver passes it on to the host.

use crate::prelude::*;

/// TD+ high, TD- low: the positive level of the pair.
const HIGH: u8 = 0b01;
/// TD+ low, TD- high.
const LOW: u8 = 0b10;
/// Both low: no voltage across the pair.
const IDLE: u8 = 0b00;

/// Steps of one turn of the transmitter's idle loop.
const POLL_STEPS: u32 = 34;
/// Link pulse period: 16 ms (802.3 allows 8 to 24) at 60 MHz.
pub const LINK_PULSE_STEPS: u32 = 960_000;

/// `ISR = mantissa << shift`, at most 31 << 27, from ISR = 0 and a left shift.
#[fragment]
fn load_isr(mantissa: u8, shift: u8) {
    x = mantissa;
    shift_in(x, 5);
    if shift > 0 {
        shift_in(null, shift);
    }
}

/// Transmitter: OUT and SET are TD+ then TD-.
///
/// The host queues the number of frame bits (8 per byte, without the frame
/// check sequence) minus one, then the frame. At least 60 bytes for a frame
/// on a real network: the host pads short ones. The program sends the
/// preamble and start frame delimiter, the frame, the CRC-32 frame check
/// sequence and the end of transmission (the pair positive for 267 ns),
/// then keeps the 9.6 us interframe gap. The host must keep the FIFO ahead
/// of the line, one word every 3.2 us: in quad mode, bursts of 4 words.
///
/// While no frame is queued, it sends a link pulse (100 ns positive) every
/// 16 ms, which a link partner needs to bring the link up.
#[program(
    out_count = 2,
    set_count = 2,
    shift(autopull, in_right = false),
    coder(tx, manchester, crc32, bit_steps = 3)
, timing(steps = [1, 2, 3, 6, 16, 37, 70], data_dependent))]
pub fn tx() {
    // Idle loop turns between link pulses, kept in ISR: a 5-bit mantissa and
    // a shift are enough, the period only has to fall in 8 to 24 ms.
    let turns = LINK_PULSE_STEPS / POLL_STEPS;
    let shift = (32 - turns.leading_zeros()).saturating_sub(5) as u8;
    load_isr((turns >> shift) as u8, shift);
    loop {
        x = isr;
        loop {
            #[delay(POLL_STEPS - 3)]
            y = status; // all ones while the TX FIFO is empty
            if y == 0 {
                break;
            }
            if dec(x) {
                continue;
            }
            set(pins, HIGH).delay(5); // link pulse
            set(pins, IDLE);
            x = isr;
        }
        shift_out(x, 32);
        // Preamble and start frame delimiter: 1010...1011, written as raw
        // half bits. A 1 is low then high, a 0 high then low.
        set(pins, LOW);
        y = 30;
        for _ in 0..=y {
            set(pins, HIGH).delay(5);
            set(pins, LOW).delay(4);
        }
        set(pins, HIGH);
        set(pins, LOW);
        set(pins, HIGH);
        crc = !null;
        y = 31;
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        osr = !crc;
        for _ in 0..=y {
            shift_out(pins, 1);
        }
        // After the second half of the last bit: positive, then idle.
        set(pins, HIGH).delay(15);
        set(pins, IDLE);
        y = 17;
        for _ in 0..=y {
            nop().delay(31);
        }
    }
}

/// Receiver on state machine `sm`: IN is the comparator output. `jmp pin`
/// tests its line error flag, IRQ flag `4 + sm`.
///
/// For each frame it returns the bits after the start frame delimiter: the
/// frame, its frame check sequence and the bit that ended it, 32 per word,
/// then a last word with the rest at its top, then a word `n`. The frame and
/// its frame check sequence are the first `n / 8` bytes; the host checks the
/// sequence. Then it raises IRQ flag `frame_irq`.
///
/// The FIFO holds 25 us of a frame, so the host reads it while the frame
/// arrives: in quad mode, bursts of 4 words. Once the flag is up, it reads
/// single words up to the count word, the word `n` at index
/// `(n + 1) / 32 + 1` of the frame, and clears the flag; the next frame's
/// first word comes at least 19 us after the end of this one.
#[program(jmp_irq = 4 + sm, shift(autopush), coder(rx, manchester, resync, bit_steps = 3), timing(steps = [1, 2, 3], after_wait = [1]))]
pub fn rx(sm: u8, frame_irq: u8) {
    y = !null; // the two bits that end the start frame delimiter, as the hunt sees them
    'frame: loop {
        isr = null;
        wait(!pin(0));
        wait(pin(0)); // a rising edge: the middle of a 1 of the preamble
        set(pins, 1); // its second half
        // Pairs of bits, 0 then 1 through the preamble, 1 then 1 at the end
        // of the delimiter. ISR starts each pair at all ones, so that pair
        // reads all ones in X.
        while {
            shift_in(pins, 1);
            x = isr;
            isr = !null;
            shift_in(pins, 1); // the next 0, or the first frame bit
            if jmp_pin() {
                continue 'frame; // a Manchester error: not in step with a preamble
            }
            x != y
        } {}
        // ISR holds the first frame bit; X is all ones. Every turn takes one
        // bit, and the frame ends with the first bit without its mid-bit
        // transition, the end of transmission.
        while {
            shift_in(pins, 1);
            if jmp_pin() {
                break;
            }
            dec(x)
        } {}
        if dec(x) {} // that bit, which the loop did not count
        push();
        isr = !x; // the bits received, minus one
        push();
        irq_set(frame_irq);
    }
}
