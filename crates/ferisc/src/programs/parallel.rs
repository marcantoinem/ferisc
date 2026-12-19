//! Parallel ports: a pattern generator and a logic analyser over up to 32
//! GPIOs in a row, and the 8080-style bus of display controllers.

use crate::prelude::*;

/// Pattern generator: `width` OUT pins (1, 2, 4, 8, 16 or 32) take the
/// next sample every `steps` steps (1 to 32): stepper motor sequences, an
/// R-2R DAC, parallel test vectors. Samples are packed `32 / width` to a
/// word, the first in the low bits. When the FIFO runs dry the pins hold
/// the last sample.
#[program(out_count = width, shift(autopull, out_right = true, pull_threshold = 32), timing(steps = [steps]))]
pub fn out(width: u8, steps: u8) {
    assert!([1, 2, 4, 8, 16, 32].contains(&width), "parallel::out: width of 1, 2, 4, 8, 16 or 32");
    assert!((1..=32).contains(&steps), "parallel::out: 1 to 32 steps a sample");
    loop {
        shift_out(pins, width).delay(steps - 1);
    }
}

/// Logic analyser: `width` IN pins (1, 2, 4, 8, 16 or 32) are sampled every
/// `steps` steps (1 to 32), `32 / width` samples to a word, the first in
/// the low bits. With `trigger`, sampling starts once input
/// `trigger.0` (counted from the IN base) reads `trigger.1`. The host must
/// read the words as fast as they come (a full FIFO stalls the sampling).
#[program(shift(autopush, in_right = true, push_threshold = 32), timing(steps = [steps]))]
pub fn capture(width: u8, steps: u8, trigger: Option<(u8, bool)>) {
    assert!([1, 2, 4, 8, 16, 32].contains(&width), "parallel::capture: width of 1, 2, 4, 8, 16 or 32");
    assert!((1..=32).contains(&steps), "parallel::capture: 1 to 32 steps a sample");
    if let Some((input, level)) = trigger {
        if level {
            wait(pin(input) == 1);
        } else {
            wait(pin(input) == 0);
        }
    }
    loop {
        shift_in(pins, width).delay(steps - 1);
    }
}

/// 8080-style write bus (ILI9341, ST7789 and character OLED controllers in
/// parallel mode, write only): the OUT pins are D0 to D7 then D/C (9 GPIOs
/// in a row), side-set is /WR. Each word is one transfer ([`command`],
/// [`data`]): /WR low with the data for a step, latched as it rises for
/// a step. ILI9341 needs 66 ns a transfer: `CLKDIV` 1 at 60 MHz (15
/// Mtransfers/s). /WR is low from reset until the program runs, so the
/// host keeps /CS high (another GPIO) until then.
#[program(side_set = 1, out_count = 9, shift(autopull, out_right = true, pull_threshold = 9), timing(steps = [1]))]
pub fn i8080() {
    // All nine OUT pins are outputs.
    #[side(1)]
    osr = !null;
    shift_out(pindirs, 9).side(1);
    loop {
        shift_out(pins, 9).side(0);
        nop().side(1);
    }
}

/// A command byte for [`i8080`] (D/C low).
pub const fn command(c: u8) -> u32 {
    c as u32
}

/// A data byte for [`i8080`] (D/C high).
pub const fn data(d: u8) -> u32 {
    d as u32 | 1 << 8
}

/// Samples of `width` bits (1, 2, 4, 8, 16 or 32) packed into words for
/// [`out`], the first in the low bits; the last word is padded with the
/// last sample, which the pins then hold.
pub fn pack(width: u8, samples: &[u32]) -> Vec<u32> {
    assert!([1, 2, 4, 8, 16, 32].contains(&width), "parallel::pack: width of 1, 2, 4, 8, 16 or 32");
    let per_word = 32 / usize::from(width);
    let last = samples.last().copied().unwrap_or(0);
    let mask = if width == 32 { u32::MAX } else { (1 << width) - 1 };
    samples
        .chunks(per_word)
        .map(|chunk| {
            (0..per_word).fold(0u32, |w, i| {
                let s = chunk.get(i).copied().unwrap_or(last) & mask;
                w | s.checked_shl(u32::from(width) * i as u32).unwrap_or(0)
            })
        })
        .collect()
}
