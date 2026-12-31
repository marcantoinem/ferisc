//! S.BUS (Futaba, FrSky): the RC receiver to flight controller link. An
//! inverted UART at 100,000 baud, 8E2, carrying 25-byte frames every 7 or
//! 14 ms: header 0x0F, 16 channels of 11 bits packed least significant
//! first, a flags byte (channels 17 and 18, frame lost, failsafe) and a
//! 0x00 footer.

use crate::prelude::*;

/// Receiver: the IN pin is the inverted line (idle low; no inverter
/// needed) and the `jmp_pin`. 10 steps per bit: `CLKDIV` 59 at 60 MHz. One
/// word per byte, the 9 bits (data then parity) at the top; [`byte`]
/// checks the parity. A stop bit that is not low raises IRQ
/// `framing_error_irq` and drops the byte.
#[program(shift(in_right = true), timing(steps = [10, 15], after_wait = [15]))]
pub fn rx(framing_error_irq: u8) {
    loop {
        wait(pin(0) == 1);
        #[delay(13)]
        x = 8;
        #[delay(7)]
        for _ in 0..=x {
            mov_isr_bit();
        }
        if jmp_pin() {
            irq_set(framing_error_irq);
            wait(pin(0) == 0);
        } else {
            push();
        }
    }
}

/// One inverted data bit into ISR: the line inverted, through Y.
#[fragment]
fn mov_isr_bit() {
    y = !pins;
    shift_in(y, 1);
}

/// Transmitter: the OUT and SET pin drives the inverted line (idle low).
/// 10 steps per bit, `CLKDIV` 59. One byte per word, as [`word`] builds
/// it (inverted, with its parity). Drive the line low (`set(pins, 0)`)
/// before enabling.
#[program(out_count = 1, set_count = 1, timing(steps = [10, 21]))]
pub fn tx() {
    loop {
        pull();
        set(pins, 1).delay(8);
        x = 8;
        for _ in 0..=x {
            shift_out(pins, 1).delay(8);
        }
        set(pins, 0).delay(19);
    }
}

/// A word for [`tx`]: `b` and its even parity bit, inverted.
pub const fn word(b: u8) -> u32 {
    let parity = b.count_ones() & 1;
    !((b as u32) | parity << 8) & 0x1FF
}

/// The byte of a word from [`rx`], `None` on a parity error.
pub const fn byte(word: u32) -> Option<u8> {
    let bits = word >> 23;
    if bits.count_ones() & 1 == 0 { Some(bits as u8) } else { None }
}

/// A frame: 16 channels (11 bits each), flags (bit 0 channel 17, bit 1
/// channel 18, bit 2 frame lost, bit 3 failsafe).
pub fn encode(channels: &[u16; 16], flags: u8) -> [u8; 25] {
    let mut frame = [0u8; 25];
    frame[0] = 0x0F;
    frame[1..23].copy_from_slice(&pack_channels(channels));
    frame[23] = flags;
    frame
}

/// 16 channels of 11 bits, least significant bit first.
pub(super) fn pack_channels(channels: &[u16; 16]) -> [u8; 22] {
    let mut packed = [0u8; 22];
    for bit in 0..16 * 11 {
        let level = channels[bit / 11] >> (bit % 11) & 1;
        packed[bit / 8] |= (level as u8) << (bit % 8);
    }
    packed
}

/// The channels and flags of a frame, `None` without its header and
/// footer.
pub fn decode(frame: &[u8; 25]) -> Option<([u16; 16], u8)> {
    if frame[0] != 0x0F || frame[24] != 0x00 {
        return None;
    }
    let mut channels = [0u16; 16];
    for (i, c) in channels.iter_mut().enumerate() {
        for b in 0..11 {
            let bit = i * 11 + b;
            if frame[1 + bit / 8] >> (bit % 8) & 1 == 1 {
                *c |= 1 << b;
            }
        }
    }
    Some((channels, frame[23]))
}
