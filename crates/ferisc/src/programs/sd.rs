//! SD cards (and MMC/eMMC in 1-bit mode), on either of their two buses.
//!
//! - **SPI mode**: [`spi::master_mode`](super::spi::master_mode)`(0, ..,
//!   8)` with chip select on a GPIO, and the frames of [`spi_command`] and
//!   the token and CRC helpers below. Cards start in SD mode and switch to
//!   SPI mode on a CMD0 with CS low.
//! - **SD bus, 1 bit**: [`bus`] drives CLK, sends commands on CMD, reads
//!   the responses on CMD and a data block on DAT0 ([`transaction`]).
//!
//! Commands carry a CRC-7 ([`crc7`]) and data blocks a CRC-16 per data
//! line ([`crc16`]), both computed and checked by the host.

use crate::prelude::*;

/// SD bus in 1-bit mode: CLK is the side-set pin; OUT, SET and the second
/// IN pin are CMD, on GPIO 0 to 7 (it changes direction; the card pulls
/// it up); IN starts at DAT0, and `jmp_pin` is CMD. A clock period is 2
/// steps (4 while it waits for a data block), and the program reads the
/// card's bits as CLK falls, through the 2-clock input synchroniser: it
/// needs `CLKDIV` 1 or more, so CLK runs at up to 15 MHz from 60 MHz
/// (`CLKDIV` 74 gives the 400 kHz of card identification). The program
/// clocks only during a transaction (none after the last one: the next
/// transaction starts with the 8 clocks a card needs), and stops CLK while
/// its RX FIFO is full, as SD allows.
///
/// One transaction per four host words ([`transaction`] builds them):
///
/// 1. and 2. 8 bits of 1 (the 8 clocks a card needs after the previous
///    transaction), then the 48 command bits (start bit, transmission bit,
///    index, argument, CRC-7, end bit), driven on CMD while CLK is low; the
///    card reads them on the rising edge.
/// 3. The response's length after its start bit, minus one (46 for R1,
///    R3, R6 and R7, 134 for R2), or 0 for none. The program clocks until
///    the card pulls CMD low, then reads both IN pins as they were at
///    every rising edge, 16 clocks per word ([`response`] keeps the CMD bits).
/// 4. The data block's length after its start bit, minus one (8 × bytes +
///    16 + 1 − 1: data, CRC-16 and end bit), or 0 for none. The program
///    clocks until DAT0 goes low, then reads DAT0 as it was at every rising edge,
///    32 bits per word, the last word's bits at its bottom ([`block`]).
///
/// Writes and the 4-bit bus are not handled.
#[program(
    side_set = 1,
    out_count = 1,
    set_count = 1,
    shift(autopush, in_right = false, out_right = false),
    timing(steps = [1, 2, 3, 4, 5, 6, 7, 8]),
)]
pub fn bus() {
    loop {
        // 8 clocks with CMD high (the card's 8 clocks after the previous
        // transaction), then the command: 32 + 24 bits, a clock each.
        pull().side(0);
        set(pindirs, 1).side(0);
        #[side(0)]
        x = 31;
        #[side(1)]
        for _ in 0..=x {
            shift_out(pins, 1).side(0);
        }
        pull().side(0);
        #[side(0)]
        x = 23;
        #[side(1)]
        for _ in 0..=x {
            shift_out(pins, 1).side(0);
        }
        set(pindirs, 0).side(0);
        // Response on CMD.
        pull().side(0);
        shift_out(y, 32).side(0);
        if (y != 0).side(0) {
            #[side(0)]
            while {
                nop().side(1);
                jmp_pin()
            } {}
            // The bits after the start bit, read as CLK falls (the inputs
            // then show the level of a clock earlier, as CLK rose).
            nop().side(1);
            #[side(1)]
            for _ in 0..=y {
                shift_in(pins, 2).side(0);
            }
            push().side(0);
        }
        // Data block on DAT0.
        pull().side(0);
        shift_out(y, 32).side(0);
        if (y != 0).side(0) {
            #[side(0)]
            while {
                shift_in(pins, 1).side(1);
                #[side(1)]
                x = isr;
                #[side(0)]
                isr = null;
                dec(x)
            } {}
            nop().side(1);
            #[side(1)]
            for _ in 0..=y {
                shift_in(pins, 1).side(0);
            }
            push().side(0);
        }
    }
}

/// Responses on the SD bus, by their length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response {
    None,
    /// R1, R1b, R3, R6, R7: 48 bits.
    Short,
    /// R2 (CID, CSD): 136 bits.
    Long,
}

impl Response {
    fn bits(self) -> usize {
        match self {
            Response::None => 0,
            Response::Short => 48,
            Response::Long => 136,
        }
    }
}

/// CRC-7 of SD commands and responses (polynomial `x^7 + x^3 + 1`, start
/// 0).
pub fn crc7(bytes: &[u8]) -> u8 {
    let mut crc: u8 = 0;
    for &byte in bytes {
        for i in (0..8).rev() {
            let top = crc >> 6 & 1 == 1;
            crc = crc << 1 & 0x7F;
            if top != (byte >> i & 1 == 1) {
                crc ^= 0x09;
            }
        }
    }
    crc
}

/// CRC-16 of a data block on one data line (CCITT, polynomial 0x1021,
/// start 0), sent most significant bit first after the data.
pub fn crc16(bytes: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &byte in bytes {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { crc << 1 ^ 0x1021 } else { crc << 1 };
        }
    }
    crc
}

/// The 6 bytes of command `index` with its argument, CRC-7 and end bit.
pub fn command(index: u8, argument: u32) -> [u8; 6] {
    let [a, b, c, d] = argument.to_be_bytes();
    let head = [0x40 | (index & 0x3F), a, b, c, d];
    [head[0], a, b, c, d, crc7(&head) << 1 | 1]
}

/// The four words of a [`bus`] transaction: command `index` with
/// `argument`, its response, and a data block of `data_bytes` (0 for none).
pub fn transaction(index: u8, argument: u32, response: Response, data_bytes: usize) -> [u32; 4] {
    let c = command(index, argument);
    let resp = response.bits().saturating_sub(2) as u32;
    let data = if data_bytes == 0 { 0 } else { 8 * data_bytes as u32 + 16 };
    [u32::from_be_bytes([0xFF, c[0], c[1], c[2]]), u32::from_be_bytes([c[3], c[4], c[5], 0]), resp, data]
}

/// The number of words [`bus`] returns for a response.
pub fn response_words(response: Response) -> usize {
    (2 * response.bits().saturating_sub(1)).div_ceil(32)
}

/// The response bytes (start bit included, as the card sent them) from
/// [`bus`]'s words for it.
pub fn response(words: &[u32], response: Response) -> Vec<u8> {
    let pairs = response.bits() - 1;
    let mut bits = vec![false]; // the start bit, seen before the words
    for i in 0..pairs {
        let word = words[i / 16];
        let in_last = i / 16 == words.len() - 1 && pairs % 16 != 0;
        let shift = if in_last { 2 * (pairs % 16 - 1 - i % 16) } else { 30 - 2 * (i % 16) };
        bits.push(word >> (shift + 1) & 1 == 1); // CMD is the second IN pin
    }
    bits.chunks(8).map(|c| c.iter().fold(0u8, |b, &x| b << 1 | u8::from(x))).collect()
}

/// The number of words [`bus`] returns for a data block of `bytes`.
pub fn block_words(bytes: usize) -> usize {
    (8 * bytes + 17).div_ceil(32)
}

/// A data block from [`bus`]'s words for it: the bytes, or `None` when
/// its CRC-16 or end bit is wrong.
pub fn block(words: &[u32], bytes: usize) -> Option<Vec<u8>> {
    let n = 8 * bytes + 17;
    let bits: Vec<bool> = (0..n)
        .map(|i| {
            let word = words[i / 32];
            let in_last = i / 32 == words.len() - 1 && n % 32 != 0;
            let shift = if in_last { n % 32 - 1 - i % 32 } else { 31 - i % 32 };
            word >> shift & 1 == 1
        })
        .collect();
    let data: Vec<u8> = bits[..8 * bytes].chunks(8).map(|c| c.iter().fold(0u8, |b, &x| b << 1 | u8::from(x))).collect();
    let crc = bits[8 * bytes..8 * bytes + 16].iter().fold(0u16, |c, &x| c << 1 | u16::from(x));
    (crc == crc16(&data) && bits[n - 1]).then_some(data)
}

/// Words for `spi::master_mode(0, .., 8)` (a byte at the top of each) that
/// send command `index` and then `answer` bytes of 0xFF, during which the
/// card answers.
pub fn spi_command(index: u8, argument: u32, answer: usize) -> Vec<u32> {
    command(index, argument).iter().map(|&b| u32::from(b) << 24).chain(std::iter::repeat_n(0xFF << 24, answer)).collect()
}

/// The start token of a data block in SPI mode.
pub const START_BLOCK: u8 = 0xFE;
