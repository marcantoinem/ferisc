//! Kansas City standard: the tone on output GPIO 8.

use super::*;

const BYTES: [u8; 3] = [0x48, 0x69, 0x00];
const SHORT: usize = 12_500;

pub fn judge(entry: &Entry) -> Verdict {
    run(|h| {
        let lines = capture(h, vec![output(0)]);
        start(h, entry);
        h.ticks(10 * 16 * SHORT);
        let words: Vec<u32> = BYTES.iter().map(|&b| u32::from(b)).collect();
        serve(h, &words, 50 * 16 * SHORT);
        let s = lines.borrow();
        let bits = demodulate(&s)?;
        // UART frames out of the bit stream.
        let mut got = Vec::new();
        let mut i = 0;
        while i < bits.len() {
            if bits[i] {
                i += 1;
                continue;
            }
            if i + 11 > bits.len() {
                break;
            }
            let byte = (0..8).fold(0u8, |v, k| v | u8::from(bits[i + 1 + k]) << k);
            check(bits[i + 9] && bits[i + 10], || format!("byte {byte:02x} without two stop bits"))?;
            got.push(byte);
            i += 11;
        }
        check(got == BYTES, || format!("bytes {got:02x?}, expected {BYTES:02x?}"))
    })
}

/// The bits of the tone: every half within 1 % of 208.33 or 416.67 us,
/// 16 short halves a 1 and 8 long halves a 0, from the first edge on.
fn demodulate(s: &[u16]) -> Result<Vec<bool>, String> {
    let e = edges(s, 0);
    check(e.len() > 10, || "no tone".into())?;
    let mut halves = Vec::new();
    for w in e[1..].windows(2) {
        let len = w[1].0 - w[0].0;
        let short = (SHORT * 99 / 100..=SHORT * 101 / 100).contains(&len);
        let long = (2 * SHORT * 99 / 100..=2 * SHORT * 101 / 100).contains(&len);
        check(short || long, || format!("a half period of {} at {}", us(len), us(w[0].0)))?;
        halves.push(short);
    }
    let mut bits = Vec::new();
    let mut i = 0;
    while i < halves.len() {
        let n = if halves[i] { 16 } else { 8 };
        if i + n > halves.len() {
            break;
        }
        check(halves[i..i + n].iter().all(|&h| h == halves[i]), || format!("a bit mixes 1200 and 2400 Hz at {}", us(e[1 + i].0)))?;
        bits.push(halves[i]);
        i += n;
    }
    Ok(bits)
}
