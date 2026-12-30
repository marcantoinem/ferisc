//! arm_tpiu: ARM TPIU formatted trace over SWO (see TASKS.md).
//!
//! SWO is GPIO 8 (an output), the OUT and SET pin: UART 8N1 at 1 Mbit/s,
//! 10 steps a bit (`CLKDIV` 5: 6 clocks a step at 60 MHz, so 1 us exactly).
//!
//! The host side ([`frames`]) builds whole 16-byte TPIU formatter frames and
//! queues each as 4 words, bytes in order, least significant byte first.
//! The program sends 16 bytes from the TX FIFO when a word is waiting at a
//! frame boundary, else a full synchronisation packet (FF FF FF 7F, kept
//! in ISR), so bytes follow each other without a gap from the start: one
//! sync packet first, then frames and sync packets.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// The CLKDIV register of the state machine: whole cycles in bits 15:0,
/// fraction (1/256) in bits 23:16 (docs/architecture.md, "clock divider").
/// 5: one step every 6 clocks, 10 steps per 1 us bit.
pub const CLKDIV: u32 = 5;

/// The pin bases of the state machine: SWO is GPIO 8.
pub fn pins() -> Pins {
    Pins {
        out_base: 8,
        set_base: 8,
        side_base: 8,
        in_base: 0,
        jmp_pin: 0,
    }
}

/// SWO sender: bytes back to back, 10 steps a bit; 16 bytes from the TX
/// FIFO (autopull) or 4 bytes of a sync packet from ISR.
#[program(
    out_count = 1,
    set_count = 1,
    shift(autopull, out_right = true, in_right = true),
    timing(steps = [10])
)]
pub fn swo_tpiu() {
    // ISR = 0x7FFFFFFF: the sync packet FF FF FF 7F, low byte first.
    isr = !null;
    shift_in(null, 1);
    // A sync packet first.
    osr = isr;
    y = 3;
    loop {
        // Start bit, 8 data bits (least significant first), stop bit; the
        // stop bit lasts until the next start bit, 10 steps on every path.
        set(pins, 0).delay(8);
        x = 7;
        for _ in 0..=x {
            shift_out(pins, 1).delay(8);
        }
        set(pins, 1);
        'boundary: {
            if dec(y) {
                break 'boundary; // more bytes in this frame or packet
            }
            x = status;
            if x == 0 {
                // A word is waiting: a frame of 16 bytes (4 words).
                #[delay(4)]
                y = 15;
                continue;
            } else {
                // Nothing waiting: a sync packet.
                osr = isr;
                #[delay(3)]
                y = 3;
                continue;
            }
        }
        nop().delay(7);
    }
}

/// The program, built.
pub fn program() -> Program {
    swo_tpiu()
}

/// Run with EXEC before enabling: SWO idles high.
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 1))]
}

/// The words that send the trace bytes `data`, each a (trace source ID 1
/// to 0x6F, byte) pair, in TPIU formatter frames: 4 words per 16-byte
/// frame, byte 0 in bits 7:0 of the first word. Each frame starts with an
/// ID byte; the last frame is padded with ID 0 (null source) data.
pub fn frames(data: &[(u8, u8)]) -> Vec<u32> {
    let mut words = Vec::new();
    // Items, then padding: data 0 from ID 0.
    let item = |i: usize| -> (u8, u8) {
        match data.get(i) {
            Some(&(id, byte)) => (id & 0x7F, byte),
            None => (0, 0),
        }
    };
    let mut next = 0;
    while next < data.len() {
        let mut frame = [0u8; 16];
        let mut aux = 0u8;
        // The ID of the byte that comes next in the frame; none at the
        // start of a frame, so that every frame starts with an ID byte.
        let mut current: Option<u8> = None;
        for k in 0..8 {
            let (a_id, a_byte) = item(next);
            let even;
            if current != Some(a_id) {
                // New ID now; the odd byte that follows is in it.
                even = a_id << 1 | 1;
                current = Some(a_id);
                if k == 7 {
                    frame[14] = even;
                    break;
                }
                frame[2 * k] = even;
                frame[2 * k + 1] = a_byte;
                next += 1;
                continue;
            }
            if k == 7 {
                // Byte 14: a data byte, its bit 0 in aux bit 7.
                frame[14] = a_byte & 0xFE;
                aux |= (a_byte & 1) << 7;
                next += 1;
                break;
            }
            let (b_id, _) = item(next + 1);
            if b_id != a_id {
                // ID change after the next byte: the odd byte is still A's
                // ID, the following ones are B's.
                even = b_id << 1 | 1;
                aux |= 1 << k;
                frame[2 * k] = even;
                frame[2 * k + 1] = a_byte;
                current = Some(b_id);
                next += 1;
            } else {
                // Two data bytes of the current ID.
                let (_, b_byte) = item(next + 1);
                frame[2 * k] = a_byte & 0xFE;
                aux |= (a_byte & 1) << k;
                frame[2 * k + 1] = b_byte;
                next += 2;
            }
        }
        frame[15] = aux;
        for w in frame.chunks(4) {
            words.push(u32::from_le_bytes([w[0], w[1], w[2], w[3]]));
        }
    }
    words
}
