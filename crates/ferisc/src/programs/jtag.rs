//! JTAG (IEEE 1149.1): boundary scan and on-chip debug of other chips.

use crate::prelude::*;

/// Probe that clocks sequences of TMS and TDI and returns TDO. OUT is TDI
/// then TMS (two GPIOs), side-set is TCK, IN is TDO. TCK is low for
/// `low_steps` (1 to 16) and high for `high_steps` (2 to 17); TDI and TMS change
/// while TCK falls and TDO is sampled as it rises, so the low phase must
/// cover the target's TCK-to-TDO delay plus two system clocks.
///
/// The host queues the number of TCK cycles minus one, then the (TMS, TDI)
/// pairs, 16 per word from bit 0: [`pack`] builds them. It gets back
/// `n / 32 + 1` words for `n` cycles: TDO, first bit at the bottom, in full
/// words, then the rest at the top of the last one. [`unpack`] reads them.
#[program(
    side_set = 1,
    out_count = 2,
    shift(autopull, autopush, out_right = true, in_right = true)
, timing(steps = [2, 3, high_steps, low_steps]))]
pub fn probe(low_steps: u8, high_steps: u8) {
    assert!(
        (1..=16).contains(&low_steps) && (2..=17).contains(&high_steps),
        "jtag::probe: low 1 to 16 steps, high 2 to 17"
    );
    loop {
        pull().side(0);
        shift_out(x, 32).side(0);
        #[side(1)]
        #[delay(high_steps - 2)]
        for _ in 0..=x {
            shift_out(pins, 2).side(0).delay(low_steps - 1);
            shift_in(pins, 1).side(1);
        }
        push().side(0);
    }
}

/// The words to queue for [`probe`]: the count, then `(tms, tdi)` pairs.
pub fn pack(pairs: &[(bool, bool)]) -> Vec<u32> {
    assert!(!pairs.is_empty(), "jtag::pack: at least one TCK cycle");
    let mut words = vec![pairs.len() as u32 - 1];
    for chunk in pairs.chunks(16) {
        words.push(chunk.iter().enumerate().fold(0, |w, (i, &(tms, tdi))| {
            w | (u32::from(tms) << 1 | u32::from(tdi)) << (2 * i)
        }));
    }
    words
}

/// The `n` TDO bits in the words [`probe`] returned for `n` cycles.
pub fn unpack(words: &[u32], n: usize) -> Vec<bool> {
    assert_eq!(
        words.len(),
        n / 32 + 1,
        "jtag::unpack: n / 32 + 1 words for n cycles"
    );
    let rest = n % 32;
    (0..n)
        .map(|i| {
            let (word, bit) = (i / 32, i % 32);
            if word < n / 32 {
                words[word] >> bit & 1 == 1
            } else {
                words[word] >> (32 - rest + bit) & 1 == 1
            }
        })
        .collect()
}
