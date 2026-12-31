//! ARINC 429, the avionics data bus: 32-bit words in bipolar return-to-zero
//! code on a twisted pair, through a line driver such as the HI-8585. A 1 is
//! HI-A then null, a 0 HI-B then null, each half a bit; at least 4 null bits
//! separate words. 100 kbit/s (high speed) or 12.5 kbit/s. Bit 1 goes first:
//! the label (bits 1 to 8, its most significant bit first), SDI (9, 10), data
//! (11 to 29), SSM (30, 31) and odd parity (32).

use crate::prelude::*;

/// Transmitter: SET pins A and B (2 in a row), a half bit of `half_steps` steps
/// (4 to 32): 100 kbit/s is 30 steps at `CLKDIV` 9. One host word per ARINC
/// word ([`word`]), then 4 null bits.
#[program(set_count = 2, shift(autopull, out_right = true, pull_threshold = 32), timing(steps = [half_steps, 3 * half_steps], data_dependent))]
pub fn tx(half_steps: u8) {
    assert!((4..=32).contains(&half_steps), "arinc429::tx: half bits of 4 to 32 steps");
    let h = half_steps;
    loop {
        y = 31;
        for _ in 0..=y {
            shift_out(x, 1);
            // The jump over the other branch evens the two out.
            if x == 0 {
                set(pins, 2).delay(h - 1);
            } else {
                set(pins, 1).delay(h - 2);
            }
            set(pins, 0).delay(h - 4);
        }
        // 4 null bits after the last one.
        nop().delay(h - 3);
        y = 6;
        for _ in 0..=y {
            nop().delay(h - 2);
        }
    }
}

/// A 32-bit word: `label` (octal on the wire, sent most significant bit
/// first), `sdi`, 19 bits of `data`, `ssm`, and the odd parity bit; bit 1
/// of the word in bit 0.
pub fn word(label: u8, sdi: u8, data: u32, ssm: u8) -> u32 {
    let w = u32::from(label.reverse_bits()) | u32::from(sdi & 3) << 8 | (data & 0x7_FFFF) << 10 | u32::from(ssm & 3) << 29;
    w | u32::from(w.count_ones().is_multiple_of(2)) << 31
}

/// (label, sdi, data, ssm) of a word, or `None` on a parity error.
pub fn fields(w: u32) -> Option<(u8, u8, u32, u8)> {
    (w.count_ones() % 2 == 1).then_some(((w as u8).reverse_bits(), (w >> 8 & 3) as u8, w >> 10 & 0x7_FFFF, (w >> 29 & 3) as u8))
}

/// Words from the line, as (A, B) samples taken at least 4 times a bit:
/// each run of HI-A or HI-B is a bit, a null of more than 2 bits ends a
/// word.
pub fn decode(samples: &[(bool, bool)], samples_per_bit: usize) -> Vec<u32> {
    let mut reader = WordReader { gap_samples: 2 * samples_per_bit, ..WordReader::default() };
    for &sample in samples {
        reader.read(sample);
    }
    reader.words
}

/// Reads the words of a line, sample by sample.
#[derive(Default)]
struct WordReader {
    /// The null samples that end a word.
    gap_samples: usize,
    previous: (bool, bool),
    word: u32,
    bit_count: u32,
    null_samples: usize,
    /// Arrival Usage: in the order of the line.
    words: Vec<u32>,
}

impl WordReader {
    fn read(&mut self, sample: (bool, bool)) {
        let is_bit = sample != self.previous && sample.0 != sample.1;
        self.previous = sample;
        match sample {
            (false, false) => self.read_null(),
            (level, _) if is_bit => self.read_bit(level),
            _ => {}
        }
    }

    fn read_bit(&mut self, bit: bool) {
        self.word |= u32::from(bit) << self.bit_count;
        self.bit_count += 1;
        self.null_samples = 0;
    }

    fn read_null(&mut self) {
        self.null_samples += 1;
        if self.null_samples == self.gap_samples {
            self.end_word();
        }
    }

    fn end_word(&mut self) {
        if self.bit_count == 32 {
            self.words.push(self.word);
        }
        self.word = 0;
        self.bit_count = 0;
    }
}
