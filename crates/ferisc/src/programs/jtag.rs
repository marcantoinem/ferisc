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

/// The (TMS, TDI) pairs for [`probe`] that put every TAP in Test-Logic-Reset
/// (five TMS high), then in Run-Test/Idle.
pub fn reset() -> Vec<(bool, bool)> {
    let mut pairs = vec![(true, false); 5];
    pairs.push((false, false));
    pairs
}

/// The (TMS, TDI) pairs for [`probe`] of one scan from Run-Test/Idle back
/// to it: the instruction register when `ir`, else the data register,
/// with the `n` bits of `value`, least significant first (the first bit
/// reaches the TAP nearest TDO). TDO then holds the `n` captured bits
/// from index 3 (DR) or 4 (IR).
pub fn scan(ir: bool, value: u64, n: usize) -> Vec<(bool, bool)> {
    assert!((1..=64).contains(&n), "jtag::scan: 1 to 64 bits");
    let mut pairs = vec![(true, false)];
    if ir {
        pairs.push((true, false));
    }
    pairs.extend([(false, false), (false, false)]);
    pairs.extend((0..n).map(|i| (i == n - 1, value >> i & 1 == 1)));
    pairs.extend([(true, false), (false, false)]);
    pairs
}

/// The JTAG debug port of an ARM core (ADIv5 JTAG-DP): 4-bit instructions
/// and the 35-bit DPACC / APACC scans that carry each debug access.
pub mod arm_dp {
    /// Instructions.
    pub const ABORT: u64 = 0b1000;
    pub const DPACC: u64 = 0b1010;
    pub const APACC: u64 = 0b1011;
    pub const IDCODE: u64 = 0b1110;
    pub const BYPASS: u64 = 0b1111;

    /// Debug port registers (A[3:2] of a DPACC scan).
    pub const CTRL_STAT: u8 = 1;
    pub const SELECT: u8 = 2;
    pub const RDBUFF: u8 = 3;

    /// ACK of a 35-bit scan: the access before it is done.
    pub const OK: u64 = 0b010;
    /// ACK of a 35-bit scan: the access before it is still running.
    pub const WAIT: u64 = 0b001;

    /// The 35 bits shifted in for an access: data, A[3:2] (register `a`, 0
    /// to 3), read when `read`.
    pub const fn access(data: u32, a: u8, read: bool) -> u64 {
        (data as u64) << 3 | ((a & 3) as u64) << 1 | read as u64
    }

    /// The 35 bits shifted out by a DPACC / APACC scan: ACK and the data
    /// read by the access before it.
    pub const fn result(bits: u64) -> (u64, u32) {
        (bits & 7, (bits >> 3) as u32)
    }
}
