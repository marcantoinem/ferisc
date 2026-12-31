//! Biphase mark code (BMC, differential Manchester) as on USB Power Delivery's
//! CC wire: a transition at every bit boundary and, for a 1, another in the
//! middle of the bit. The wire's polarity does not matter.

use super::spdif::Coder;
use crate::prelude::*;

/// Receiver with clock recovery: the IN pin, also the `jmp_pin`. A half bit is
/// `half_steps` steps (even, 8 to 20); USB-PD's 300 kbit/s is `half_steps` 10
/// at `CLKDIV` 9 and 60 MHz. The line is read 3/4 of a bit after each bit
/// boundary and a 1 has changed in between, so the sender's rate may be off by
/// several percent.
///
/// 32 bits per word, the first received at the bottom ([`bits`]). A stream
/// locks at its first 0 bit. A packet's last bits stay in the ISR until the
/// next packets fill the word, or the host pushes them with `EXEC`.
#[program(shift(autopush, in_right = true, push_threshold = 32), timing(steps = [1, 2, 3 * half_steps / 2 - 2], after_wait = [1, 2]))]
pub fn rx(half_steps: u8) {
    assert!(
        half_steps.is_multiple_of(2) && (8..=20).contains(&half_steps),
        "bmc::rx: half bits of 8 to 20 steps, even"
    );
    let wait = 3 * half_steps / 2 - 4;
    y = !null;
    wait(pin(0) == 1);
    loop {
        if jmp_pin() {
            nop().delay(wait);
            if jmp_pin() {
                shift_in(null, 1);
                wait(pin(0) == 0);
            } else {
                shift_in(y, 1);
                wait(pin(0) == 1);
            }
        } else {
            nop().delay(wait);
            if jmp_pin() {
                shift_in(y, 1);
                wait(pin(0) == 0);
            } else {
                shift_in(null, 1);
                wait(pin(0) == 1);
            }
        }
    }
}

/// The bits in words from [`rx`], in the order received.
pub fn bits(words: &[u32]) -> Vec<bool> {
    words.iter().flat_map(|&w| (0..32).map(move |i| w >> i & 1 == 1)).collect()
}

/// The half cells of `bits` coded from a low line, packed 32 to a word, the
/// first at the top, for `spdif::tx` (one half cell per step). The last bit
/// gets a closing edge, as USB-PD requires: a low half cell if it ends high, a
/// high then a low one if it ends low. The last word is padded low.
pub fn encode(bits: &[bool]) -> Vec<u32> {
    let mut coder = Coder::default();
    bits.iter().for_each(|&b| coder.bit(b));
    let Coder { level, mut cells } = coder;
    if !level {
        cells.push(true);
    }
    cells.push(false);
    cells
        .chunks(32)
        .map(|c| c.iter().enumerate().fold(0, |w, (i, &x)| w | u32::from(x) << (31 - i)))
        .collect()
}
