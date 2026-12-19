//! USB low speed (1.5 Mbit/s) and full speed (12 Mbit/s): a whole device,
//! or host, on two state machines. [`rx`] receives packets; [`half_duplex`]
//! sends them and finds the end of each packet for [`rx`]. The line coders
//! do NRZI and bit stuffing; the host checks and adds the CRCs ([`crc16`]).
//!
//! - Low speed: 1.5 Mbit/s is 40 clocks per bit at 60 MHz, 10 steps per
//!   bit with `CLKDIV` 3. The pair is D-, D+ (J is D- high).
//! - Full speed: 12 Mbit/s is 5 clocks per bit at 60 MHz, 5 steps per bit
//!   with `CLKDIV` 0 ([`FULL_SPEED_BIT_STEPS`]), and `filter_steps` 1. The
//!   same programs take the pair the other way round: D+, D- (J is D+
//!   high). A data packet of 64 bytes is 17 FIFO words, sent at one word
//!   per 160 clocks: the host feeds the TX FIFO in quad bursts.
//!
//! The programs send what the host queues and return what they receive;
//! they do not answer on their own. USB leaves 7.5 bit times before an
//! answer (ACK, NAK, data) must start: 5 us at low speed, 625 ns at full
//! speed, which is shorter than a round trip through the host interface.
//! At full speed these programs therefore suit bus monitoring and
//! exchanges whose other side waits for the answer, as the tests' host
//! model does; a full speed device on a real host would need the answer
//! decided on the chip.

/// Steps per bit at full speed with `CLKDIV` 0 at 60 MHz.
pub const FULL_SPEED_BIT_STEPS: u8 = 5;

use crate::prelude::*;

/// Receiver of low-speed packets, `bit_steps` steps per bit (1 to 32): IN
/// starts at D-, and `jmp_pin` tests IRQ flag `eop_irq`, which
/// [`half_duplex`] raises on the end of packet. Run them with the same `CLKDIV`. The line
/// coder undoes the NRZI and the bit stuffing, and follows the
/// transmitter's clock (resync).
///
/// The program waits for the SYNC field, then returns the packet from the
/// PID on, least significant bit first, 32 bits per word, then a last word
/// with the remaining bits at its top, then a word `n`: the number of bits
/// in those words. The last one or two were sampled in the end of packet,
/// before [`half_duplex`] raised its flag: the packet is the first `n / 8` bytes.
/// The host checks the CRC; [`packet`] gives the bytes.
#[program(jmp_irq = eop_irq, shift(autopush, in_right = true), coder(rx, nrzi, stuff_ones, resync, stuff_len = 6, bit_steps = bit_steps), timing(steps = [1, 2, 4, 5], after_wait = [1]))]
pub fn rx(bit_steps: u8, eop_irq: u8) {
    loop {
        set(pins, 1); // the line is at J
        isr = null;
        wait(pin(0) == 0); // the first K of SYNC
        // SYNC is seven 0s and a 1. Four steps a bit, and one more before
        // the first bit of the PID: 5 steps per bit is enough (full speed).
        while {
            shift_in(pins, 1);
            x = isr;
            isr = null;
            x == 0
        } {}
        x = !null;
        while {
            shift_in(pins, 1);
            if jmp_pin() {
                break; // that bit was the end of packet
            }
            dec(x)
        } {}
        if dec(x) {} // that bit, which the loop did not count
        push();
        isr = !x;
        push();
        wait(pin(0) == 1); // J after the end of packet
    }
}

/// Transmitter and end of packet detector of a half-duplex link, on one
/// state machine: with [`rx`] on a second one, a whole low-speed device (or
/// host) on two state machines. OUT, SET and IN start at D-, D+ is the next
/// GPIO. To share the pair with the other side, D- and D+ must be GPIO 0
/// to 7, where the pins have a direction; on other pins the outputs are
/// always on (a transmitter alone, or a receiver that never sends).
/// Run both with the same `CLKDIV`, `bit_steps` steps per bit (1 to 32).
///
/// While its TX FIFO is empty, it watches the line: SE0 at two samples
/// `filter_steps` (1 to 32) steps apart raises IRQ flag `eop_irq` for
/// [`rx`]; shorter ones are crossings between J and K. The end of packet
/// lasts two bits, so `filter_steps` must leave
/// 6 + 2 × `filter_steps` <= 2 × `bit_steps` (3 at low speed with 10 steps
/// per bit, 1 at full speed).
/// A packet the host queues goes out at once: the program drives J, takes
/// the pair, sends SYNC and the packet with NRZI and bit stuffing, then the
/// end of packet, keeps J for one bit and lets the pair go.
///
/// It sends any packet: tokens, data packets (empty ones too) and
/// handshakes. The host gives the whole packet, CRC included, as
/// [`frame`] builds it, and queues it when the line is its turn, after the
/// packet it answers. [`rx`] returns the packets sent this way too, since
/// it reads the same pair: this program raises `eop_irq` at their end, and
/// the host drops them.
#[program(
    out_count = 2,
    set_count = 2,
    shift(autopull, in_right = false),
    coder(tx, nrzi, stuff_ones, stuff_len = 6, bit_steps = bit_steps),
    timing(steps = [1, 2, 3, 4, 5, 6, bit_steps, filter_steps], after_wait = [3, 4]),
)]
pub fn half_duplex(bit_steps: u8, filter_steps: u8, eop_irq: u8) {
    assert!(
        (1..=32).contains(&filter_steps) && 6 + 2 * u16::from(filter_steps) <= 2 * u16::from(bit_steps),
        "usb::half_duplex: filter of 1 to 32 steps, 6 + 2 × filter <= 2 × bit_steps"
    );
    loop {
        x = !status;
        if x != 0 {
            set(pins, 1); // J, and the coder starts from J
            set(pindirs, 3);
            pull(); // drops what the previous packet left in OSR
            shift_out(x, 32);
            for _ in 0..=x {
                shift_out(pins, 1);
            }
            set(pins, 0);
            set(pins, 0);
            irq_set(eop_irq); // the end of this packet, for the receiver
            set(pins, 1).delay(bit_steps - 1); // J for one bit
            set(pindirs, 0);
        }
        // SE0 at two samples `filter_steps` steps apart: crossings between
        // J and K are shorter. `jmp x--` is the test for x != 0 (x is not
        // used after). A turn of this loop is 6 + `filter_steps` steps, so
        // an end of packet (two bits of SE0) is seen as long as
        // 6 + 2 × `filter_steps` <= 2 × `bit_steps`: 1 at full speed.
        isr = null;
        shift_in(pins, 2).delay(filter_steps - 1);
        shift_in(pins, 2);
        x = isr;
        if dec(x) {
            continue; // J or K
        }
        irq_set(eop_irq);
        wait(pin(0) == 1);
    }
}

/// CRC-16 of a data packet's payload as USB sends it: the two bytes that
/// follow the payload.
pub fn crc16(payload: &[u8]) -> [u8; 2] {
    let mut crc: u16 = 0xFFFF;
    for &byte in payload {
        for i in 0..8 {
            let bit = (byte >> i) & 1 == 1;
            let top = crc & 1 == 1;
            crc >>= 1;
            if top != bit {
                crc ^= 0xA001; // 0x8005 reflected
            }
        }
    }
    (!crc).to_le_bytes()
}

/// The words [`half_duplex`] takes for a packet given from its PID on, CRC
/// included: the bit count with SYNC, minus one, then SYNC and the bytes,
/// first bit at the bottom of each word.
pub fn frame(packet: &[u8]) -> Vec<u32> {
    assert!(!packet.is_empty(), "usb::frame: at least the PID");
    let bytes: Vec<u8> = std::iter::once(0x80)
        .chain(packet.iter().copied())
        .collect();
    let mut words = vec![8 * bytes.len() as u32 - 1];
    words.extend(
        bytes
            .chunks(4)
            .map(|c| c.iter().rev().fold(0u32, |w, &b| w << 8 | u32::from(b))),
    );
    words
}

/// The bytes of a packet from the words [`rx`] returned (its count word
/// last): the PID, the payload and the CRC. The bits sampled in the end of
/// packet are dropped.
pub fn packet(words: &[u32]) -> Vec<u8> {
    let (&n, data) = words
        .split_last()
        .expect("usb::packet: at least the count word");
    let bits = n as usize / 8 * 8;
    let full = bits / 32;
    let mut stream = Vec::with_capacity(bits);
    for i in 0..bits {
        let word = data[i / 32];
        let rest = (n as usize) % 32;
        let bit = if i / 32 < full || rest == 0 {
            word >> (i % 32)
        } else {
            word >> (32 - rest + i % 32)
        };
        stream.push(bit & 1 == 1);
    }
    stream
        .chunks(8)
        .filter(|c| c.len() == 8)
        .map(|c| c.iter().rev().fold(0u8, |b, &bit| b << 1 | u8::from(bit)))
        .collect()
}
