//! CAN FD (ISO 11898-1:2015) base frames without bit rate switching: up to
//! 64 data bytes at the nominal bit rate, with the CRC-17 or CRC-21 of ISO
//! CAN FD, which covers the dynamic stuff bits and the stuff count.
//!
//! - [`tx`] sends a frame the host built with [`frame`] (stuff bits, stuff
//!   count, fixed stuff bits and CRC included) and reports the ACK slot.
//! - A receiving node is [`rx`] (one state machine: destuffs the frame and
//!   returns it) and one [`checker`] per CRC length (one state machine
//!   each: runs the raw bits, dynamic stuff bits included, through its line
//!   coder's CRC and acknowledges a frame whose CRC matches). Frames of up
//!   to 16 bytes use CRC-17, longer ones CRC-21: a node that receives both
//!   runs two checkers, three state machines in all.
//!
//! Bit rates: `bit_steps` steps per bit, 16 or more (the receivers' work
//! between two bits takes up to 14 steps): 1 Mbit/s with 20 steps of
//! 3 clocks (`CLKDIV` 2) at 60 MHz, up to 3.75 Mbit/s at 16 steps of one
//! clock. All on one bus (in the tests) they share a transceiver whose
//! TXD is the AND of the transmitter's and the checkers' pins.

use crate::prelude::*;

/// CRC-17 polynomial (`0x3685B`) without its leading term, top-aligned.
pub const CRC17: u32 = 0x1685B << 15;
/// CRC-21 polynomial (`0x302899`) without its leading term, top-aligned.
pub const CRC21: u32 = 0x10_2899 << 11;

/// Transmitter: OUT and SET are the TX pin, IN the RX pin. The host queues
/// the number of bits minus one, then the bits from start of frame to the
/// last CRC bit, first bit at the top of each word ([`frame`] and
/// [`words`]). The program sends them, the CRC delimiter, reads the ACK
/// slot and pushes it (0: acknowledged), then keeps the bus recessive for
/// the ACK delimiter, end of frame and intermission (11 bits).
#[program(
    out_count = 1,
    set_count = 1,
    shift(autopull, out_right = false, in_right = false),
    coder(tx, bit_steps = bit_steps),
    timing(steps = [1, 2, 3, 4, bit_steps / 2]),
)]
pub fn tx(bit_steps: u8) {
    assert!((4..=32).contains(&bit_steps), "can_fd::tx: 4 to 32 steps per bit");
    loop {
        pull(); // the count word; drops what the previous frame left
        shift_out(x, 32);
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        set(pins, 1); // CRC delimiter
        set(pins, 1).delay(bit_steps / 2 - 1); // ACK slot, to its middle
        shift_in(pins, 1);
        push();
        x = 10;
        for _ in 0..=x {
            set(pins, 1); // ACK delimiter, end of frame, intermission
        }
    }
}

/// Receiver: IN and `jmp_pin` are the RX pin. It waits for 11 recessive
/// bits (bus idle), then for a start of frame, destuffs the frame and
/// returns it: a word with the 22 bits of SOF, identifier, RRS, IDE, FDF,
/// res, BRS, ESI and DLC (at the bottom), then the data, 4 bytes per word,
/// the last word with the remaining 0 to 3 bytes at the bottom: [`decode`]. It raises IRQ flags `irq` and
/// `irq + 1` at the start of frame and `irq + 2` and `irq + 3` at the end
/// of the data field, for the [`checker`]s.
///
/// 48 words on two pages (frames of more than 8 bytes take the second, by
/// falling through and back by the wrap), loaded at a page start; it
/// starts with the end of a frame, so the host jumps it to its idle wait
/// first: `EXEC` [`rx_start`].
#[program(
    shift(autopush, in_right = false),
    coder(rx, resync, stuff_len = 5, bit_steps = bit_steps),
    timing(steps = [1, 2, 3, 4, 6, 9, 14, 15, 16, 17, 19], after_wait = [4]),
)]
pub fn rx(bit_steps: u8, irq: u8) {
    assert!((16..=32).contains(&bit_steps), "can_fd::rx: 16 to 32 steps per bit");
    assert!(irq <= 4, "can_fd::rx: flags irq to irq + 3");
    loop {
        // The data of a frame of up to 8 bytes: Y bytes (0 after a longer
        // frame, which ends here too).
        while dec(y) {
            x = 7;
            for _ in 0..=x {
                shift_in(pins, 1);
            }
        }
        irq_set(irq + 2);
        irq_set(irq + 3);
        push();
        // Bus idle: 11 recessive bits in a row (a line operation each; no
        // SET pin). The program starts here: [`rx_start`]. Placed so that
        // the test of the DLC ends the page.
        place(15);
        'idle: loop {
            x = 10;
            for _ in 0..=x {
                set(pins, 0);
                if !jmp_pin() {
                    continue 'idle;
                }
            }
            break;
        }
        wait(pin(0) == 0);
        irq_set(irq);
        irq_set(irq + 1);
        x = 21;
        for _ in 0..=x {
            shift_in(pins, 1);
        }
        // The header in a word of its own; DLC: its low 3 bits in Y, its
        // top bit in X.
        osr = isr;
        push();
        shift_out(y, 3);
        shift_out(x, 1);
        if x == 0 {
            continue; // 0 to 7 bytes
        }
        // 8 to 64 bytes, on the next page (reached by falling through,
        // back by the wrap): 2 + Y words of 4 bytes up to 24 bytes (DLC
        // 12), then 32, 48 and 64 bytes.
        place(32);
        x = 7;
        if x == y {
            y = 14;
        }
        x = 6;
        if x == y {
            y = 10;
        }
        x = 5;
        if x == y {
            y = 6;
        }
        x = 31;
        for _ in 0..=x {
            shift_in(pins, 1);
        }
        while {
            x = 31;
            for _ in 0..=x {
                shift_in(pins, 1);
            }
            dec(y)
        } {}
    }
}

/// The instruction that starts [`rx`] (a `jmp` to its idle wait), for
/// `EXEC` before enabling it: the program begins with the end of the
/// previous frame.
pub fn rx_start(program: &Program) -> u16 {
    u16::from(program.label("idle"))
}

/// CRC checker for frames of up to 16 bytes (`crc21` false: CRC-17) or
/// more (`crc21`: CRC-21), with [`rx`] on another state machine (same
/// `CLKDIV`, same `irq`). IN is the RX pin, OUT and SET the pin that
/// drives the ACK slot (ANDed into the transceiver's TXD).
///
/// From the start of frame that [`rx`] signals, it runs every bit, dynamic
/// stuff bits included, through the CRC, until [`rx`] signals the end of
/// the data field; then the stuff count and the CRC, skipping the fixed
/// stuff bits. It pushes the stuff count and CRC bits as received (at the
/// bottom of a word), then the CRC remainder (0 when it matches), and
/// drives the ACK slot dominant when it matches. A checker for the other
/// length finds a mismatch and lets the slot pass.
#[program(
    out_count = 1,
    set_count = 1,
    jmp_irq = irq + 2 + u8::from(crc21),
    shift(in_right = false, out_right = false),
    coder(rx, resync, crc32, bit_steps = bit_steps, crc_poly32 = if crc21 { CRC21 } else { CRC17 }),
    timing(steps = [1, 2, 3, 12, bit_steps, bit_steps / 2, bit_steps / 2 + 1], after_wait = [1]),
)]
pub fn checker(bit_steps: u8, crc21: bool, irq: u8) {
    assert!((16..=32).contains(&bit_steps), "can_fd::checker: 16 to 32 steps per bit");
    let groups = if crc21 { 6 } else { 5 }; // stuff count and CRC: 4 bits after each fixed stuff bit
    loop {
        set(pins, 1);
        x = 1;
        crc = reverse(x); // a 1, then zeros
        wait(irq(irq + u8::from(crc21)));
        // Each bit is polled 12 steps after its sample: rx raises the end
        // of the data field at most 8 steps after the last data bit's.
        loop {
            shift_in(pins, 1);
            nop().delay(10);
            if jmp_pin() {
                break;
            }
        }
        isr = null;
        x = groups - 1;
        for _ in 0..=x {
            set(pins, 1); // a fixed stuff bit, out of the CRC
            y = 3;
            for _ in 0..=y {
                shift_in(pins, 1);
            }
        }
        set(pins, 1);
        shift_in(pins, 1); // the last CRC bit
        set(pins, 1); // CRC delimiter, at its middle
        push();
        x = crc;
        isr = x;
        push();
        if (x == 0).delay(bit_steps / 2 - 6) {
            // From the start of the ACK slot to its end (the `set` that
            // starts the loop).
            #[delay(bit_steps - 1)]
            pins = null;
        }
    }
}

/// Data bytes of a DLC.
pub const fn data_len(dlc: u8) -> usize {
    match dlc {
        0..=8 => dlc as usize,
        9 => 12,
        10 => 16,
        11 => 20,
        12 => 24,
        13 => 32,
        14 => 48,
        _ => 64,
    }
}

/// The DLC of a data field of `len` bytes (0 to 8, 12, 16, 20, 24, 32, 48,
/// 64).
pub fn dlc(len: usize) -> u8 {
    (0..16).find(|&d| data_len(d) == len).unwrap_or_else(|| panic!("can_fd: no DLC for {len} bytes"))
}

/// The CRC of ISO CAN FD over `bits` (start value a 1 then zeros).
pub fn crc(bits: &[bool], crc21: bool) -> u32 {
    let (width, poly) = if crc21 { (21, 0x30_2899) } else { (17, 0x3_685B) };
    let mask = (1u32 << width) - 1;
    let mut crc = 1u32 << (width - 1);
    for &b in bits {
        let top = crc >> (width - 1) & 1 == 1;
        crc = crc << 1 & mask;
        if top != b {
            crc ^= poly & mask;
        }
    }
    crc
}

/// The bits of a base frame on the bus, from start of frame to the last
/// CRC bit: identifier, FDF 1, BRS 0, `esi`, DLC, data, with the dynamic
/// stuff bits, the stuff count (Gray code and parity), the fixed stuff
/// bits and the CRC.
pub fn frame(id: u16, data: &[u8], esi: bool) -> Vec<bool> {
    let dlc = dlc(data.len());
    let mut logical = vec![false];
    logical.extend((0..11).rev().map(|i| id >> i & 1 == 1));
    logical.extend([false, false, true, false, false, esi]); // RRS, IDE, FDF, res, BRS, ESI
    logical.extend((0..4).rev().map(|i| dlc >> i & 1 == 1));
    logical.extend(data.iter().flat_map(|&b| (0..8).rev().map(move |i| b >> i & 1 == 1)));
    // Dynamic stuffing.
    let mut wire: Vec<bool> = Vec::new();
    let mut stuffed = 0u32;
    let mut run = 0;
    for &b in &logical {
        if run == 5 {
            let s = !wire[wire.len() - 1];
            wire.push(s);
            stuffed += 1;
            run = 1;
        }
        if wire.last() == Some(&b) {
            run += 1;
        } else {
            run = 1;
        }
        wire.push(b);
    }
    // A dynamic stuff bit due after the data field is the fixed one.
    let gray = (stuffed % 8) ^ (stuffed % 8 >> 1);
    let count = [gray >> 2 & 1 == 1, gray >> 1 & 1 == 1, gray & 1 == 1, gray.count_ones() % 2 == 1];
    let crc21 = data.len() > 16;
    let mut covered = wire.clone();
    covered.extend(count);
    let crc = crc(&covered, crc21);
    let width = if crc21 { 21 } else { 17 };
    let tail: Vec<bool> = count.into_iter().chain((0..width).rev().map(|i| crc >> i & 1 == 1)).collect();
    for group in tail.chunks(4) {
        let fixed = !wire[wire.len() - 1];
        wire.push(fixed);
        wire.extend(group);
    }
    wire
}

/// The words [`tx`] takes for frame bits: the count minus one, then the
/// bits, first at the top.
pub fn words(bits: &[bool]) -> Vec<u32> {
    let mut words = vec![bits.len() as u32 - 1];
    words.extend(bits.chunks(32).map(|c| c.iter().enumerate().fold(0u32, |w, (i, &b)| w | u32::from(b) << (31 - i))));
    words
}

/// The number of words [`rx`] returns for a frame whose header word is
/// `header`.
pub fn rx_words(header: u32) -> usize {
    2 + data_len((header & 15) as u8) / 4
}

/// A received frame: identifier, ESI and data, from [`rx`]'s words.
pub fn decode(words: &[u32]) -> (u16, bool, Vec<u8>) {
    let header = words[0];
    let len = data_len((header & 15) as u8);
    let mut data = Vec::with_capacity(len);
    for k in 0..len {
        let (word, byte) = (words[1 + k / 4], k % 4);
        let in_word = if k / 4 < len / 4 { 4 } else { len % 4 };
        data.push((word >> (8 * (in_word - 1 - byte))) as u8);
    }
    ((header >> 10 & 0x7FF) as u16, header >> 4 & 1 == 1, data)
}
