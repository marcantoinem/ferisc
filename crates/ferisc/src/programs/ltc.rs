//! SMPTE linear timecode (LTC, SMPTE 12M): 80-bit frames, one per video
//! frame, biphase-mark coded on an audio line: hours, minutes, seconds,
//! frames in BCD, user bits, and a sync word. The host codes the line
//! ([`encode`]) and [`spdif::tx`](super::spdif::tx) puts one half cell out
//! per step: 160 half cells per frame, 4,800 steps per second at 30
//! frames (`CLKDIV` 12499 at 60 MHz), 4,000 at 25 (14999).

/// A timecode: hours, minutes, seconds, frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timecode {
    pub hours: u8,
    pub minutes: u8,
    pub seconds: u8,
    pub frames: u8,
}

/// Step rate for `fps` frames per second.
pub const fn step_hz(fps: u64) -> u64 {
    fps * 160
}

/// The 80 bits of a frame, bit 0 first.
pub fn bits(tc: Timecode, user: u32) -> [bool; 80] {
    let mut b = [false; 80];
    let mut put = |at: usize, n: usize, v: u32| (0..n).for_each(|i| b[at + i] = v >> i & 1 == 1);
    let user_nibbles = [0, 8, 16, 24, 32, 40, 48, 56];
    for (i, &at) in user_nibbles.iter().enumerate() {
        put(at + 4, 4, user >> (4 * i) & 15);
    }
    put(0, 4, u32::from(tc.frames % 10));
    put(8, 2, u32::from(tc.frames / 10));
    put(16, 4, u32::from(tc.seconds % 10));
    put(24, 3, u32::from(tc.seconds / 10));
    put(32, 4, u32::from(tc.minutes % 10));
    put(40, 3, u32::from(tc.minutes / 10));
    put(48, 4, u32::from(tc.hours % 10));
    put(56, 2, u32::from(tc.hours / 10));
    // Sync word, bits 64 to 79: 0011 1111 1111 1101.
    put(64, 16, 0xBFFC);
    // Polarity correction (bit 27 at 30 fps): an even number of zeros in
    // the frame, so every frame starts at the same level.
    let zeros = b.iter().filter(|&&x| !x).count();
    b[27] = zeros % 2 == 1;
    b
}

/// The half cells of consecutive `frames` (timecode, user bits), as words
/// for `spdif::tx`, first at the top: each bit starts with a transition,
/// and a 1 has another in its middle.
pub fn encode(frames: &[(Timecode, u32)]) -> Vec<u32> {
    let mut level = false;
    let mut cells = Vec::new();
    for &(tc, user) in frames {
        for b in bits(tc, user) {
            level = !level;
            cells.push(level);
            if b {
                level = !level;
            }
            cells.push(level);
        }
    }
    cells
        .chunks(32)
        .map(|c| (0..32).fold(0u32, |w, i| w << 1 | u32::from(c.get(i).copied().unwrap_or(level))))
        .collect()
}

/// Decodes the 80 bits of a frame.
pub fn decode(bits: &[bool; 80]) -> Option<Timecode> {
    let get = |at: usize, n: usize| (0..n).fold(0u8, |v, i| v | u8::from(bits[at + i]) << i);
    let sync = (0..16).fold(0u32, |v, i| v | u32::from(bits[64 + i]) << i);
    (sync == 0xBFFC).then(|| Timecode {
        frames: get(8, 2) * 10 + get(0, 4),
        seconds: get(24, 3) * 10 + get(16, 4),
        minutes: get(40, 3) * 10 + get(32, 4),
        hours: get(56, 2) * 10 + get(48, 4),
    })
}
