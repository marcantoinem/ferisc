//! USB low-speed: data packets with NRZI and bit stuffing on a differential
//! pair.

use crate::prelude::*;

/// Data packet transmitter: SYNC, PID, payload, CRC-16 and end of packet,
/// `bit_steps` steps per bit (1 to 32). The line coder does NRZI, stuffing
/// after six ones and the CRC-16 (polynomial 0x8005). 1.5 Mbit/s is 40
/// clocks per bit at 60 MHz: for example 10 steps per bit with `CLKDIV` 3.
///
/// The first OUT/SET pin is D-, the second is D+. The host queues
/// the number of payload bits, minus one, then SYNC (0x80), the PID and the
/// payload, first bit at the bottom of each word. The payload cannot be
/// empty.
#[program(
    out_count = 2,
    set_count = 2,
    shift(autopull),
    coder(tx, nrzi, stuff_ones, stuff_len = 6, bit_steps = bit_steps, crc_poly = 0x8005),
)]
pub fn tx(bit_steps: u8) {
    loop {
        shift_out(x, 32);
        y = 15;
        for _ in 0..=y {
            shift_out(pins, 1); // SYNC and PID, outside the CRC
        }
        crc = !null;
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        osr = !crc;
        y = 15;
        for _ in 0..=y {
            shift_out(pins, 1);
        }
        // SE0 for two bits, after a stuff bit that is still due, then J.
        set(pins, 0);
        set(pins, 0);
        set(pins, 1);
        shift_out(null, 32); // drop the rest of the CRC word
    }
}

/// Receiver of low-speed packets, `bit_steps` steps per bit (1 to 32): IN
/// starts at D-, and `jmp_pin` tests IRQ flag `eop_irq`, which [`se0`]
/// raises on the end of packet. Run them with the same `CLKDIV`. The line
/// coder undoes the NRZI and the bit stuffing, and follows the
/// transmitter's clock (resync).
///
/// The program waits for the SYNC field, then returns the packet from the
/// PID on, least significant bit first, 32 bits per word, then a last word
/// with the remaining bits at its top, then a word `n`: the number of bits
/// in those words. The last one or two were sampled in the end of packet,
/// before [`se0`] raised its flag: the packet is the first `n / 8` bytes.
/// The host checks the CRC; [`packet`] gives the bytes.
#[program(jmp_irq = eop_irq, shift(autopush, in_right = true), coder(rx, nrzi, stuff_ones, resync, stuff_len = 6, bit_steps = bit_steps))]
pub fn rx(bit_steps: u8, eop_irq: u8) {
    loop {
        set(pins, 1); // the line is at J
        isr = null;
        wait(pin(0) == 0); // the first K of SYNC
        // SYNC is seven 0s and a 1.
        loop {
            shift_in(pins, 1);
            x = isr;
            isr = null;
            if x != 0 {
                break;
            }
        }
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

/// End of packet detector for [`rx`]: IN starts at D-, D+ is the next GPIO.
/// Both lines low (SE0) for `filter_steps` (1 to 32) more steps raise IRQ
/// flag `eop_irq`; shorter ones are crossings between J and K.
#[program(shift(in_right = false))]
pub fn se0(filter_steps: u8, eop_irq: u8) {
    assert!((1..=32).contains(&filter_steps), "usb::se0: filter of 1 to 32 steps");
    loop {
        wait(pin(0) == 0);
        isr = null;
        shift_in(pins, 2);
        x = isr;
        if x != 0 {
            continue; // K
        }
        nop().delay(filter_steps - 1);
        isr = null;
        shift_in(pins, 2);
        x = isr;
        if x != 0 {
            continue;
        }
        irq_set(eop_irq);
        wait(pin(0) == 1);
    }
}

/// The bytes of a packet from the words [`rx`] returned (its count word
/// last): the PID, the payload and the CRC. The bits sampled in the end of
/// packet are dropped.
pub fn packet(words: &[u32]) -> Vec<u8> {
    let (&n, data) = words.split_last().expect("usb::packet: at least the count word");
    let bits = n as usize / 8 * 8;
    let full = bits / 32;
    let mut stream = Vec::with_capacity(bits);
    for i in 0..bits {
        let word = data[i / 32];
        let rest = (n as usize) % 32;
        let bit = if i / 32 < full || rest == 0 { word >> (i % 32) } else { word >> (32 - rest + i % 32) };
        stream.push(bit & 1 == 1);
    }
    stream.chunks(8).filter(|c| c.len() == 8).map(|c| c.iter().rev().fold(0u8, |b, &bit| b << 1 | u8::from(bit))).collect()
}
