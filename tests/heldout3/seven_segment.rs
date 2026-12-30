//! Multiplexed display: segments a..dp on GPIO 0 to 7, selects on outputs
//! GPIO 8 to 11.

use super::*;

/// "1234" then "AbCd" (dp on the second digit), as segment bytes.
const IMAGES: [[u8; 4]; 2] = [[0x06, 0x5B, 0x4F, 0x66], [0x77, 0x7C | 0x80, 0x39, 0x5E]];

fn word(image: [u8; 4]) -> u32 {
    u32::from_le_bytes(image)
}

pub fn judge(entry: &Entry) -> Verdict {
    run(|h| {
        let mut probes: Vec<Probe> = (0..8).map(pad).collect();
        probes.extend((0..4).map(output));
        let lines = capture(h, probes);
        start(h, entry);
        h.ticks(3000 * US);
        let first = lines.borrow().len();
        serve(h, &[word(IMAGES[0])], 13_000 * US);
        let second = lines.borrow().len();
        serve(h, &[word(IMAGES[1])], 13_000 * US);
        let s = lines.borrow();
        check_display(&s, first, second)?;
        // sigrok reads the segments while a digit is on.
        let gated: Vec<u16> = s.iter().map(|&w| if w >> 8 & 15 != 0 { w & 0xFF } else { 0 }).collect();
        let text = sigrok("r3_seven_segment", &gated, 60_000_000, "seven_segment:a=0:b=1:c=2:d=3:e=4:f=5:g=6:dp=7", "seven_segment");
        let want_a: Vec<&str> = ["1", "2", "3", "4"].to_vec();
        let want_b: Vec<&str> = ["A", "b.", "C", "d"].to_vec();
        let mut chars: Vec<&str> = text.iter().map(|t| t.as_str()).filter(|t| !t.trim().is_empty()).collect();
        chars.dedup();
        let a = chars.iter().position(|&c| c == "1").ok_or_else(|| format!("sigrok read {chars:?}"))?;
        let b = chars.iter().position(|&c| c == "A").ok_or_else(|| format!("sigrok read {chars:?}"))?;
        let ok_a = chars[a..b].chunks(4).all(|c| c == &want_a[..c.len()]);
        let ok_b = chars[b..].chunks(4).all(|c| c == &want_b[..c.len()]);
        check(ok_a && ok_b && b - a >= 8, || format!("sigrok seven_segment read {chars:?}"))
    })
}

/// Timing and content of the multiplexing. `first` and `second` are the
/// samples at which the two words were queued.
fn check_display(s: &[u16], first: usize, second: usize) -> Verdict {
    // Periods with a select on: (start, end, digit, segments).
    let mut on: Vec<(usize, usize, usize, u8)> = Vec::new();
    let mut cur: Option<(usize, usize, u8)> = None;
    for (t, &w) in s.iter().enumerate() {
        let sel = w >> 8 & 15;
        let segs = (w & 0xFF) as u8;
        check(sel.count_ones() <= 1, || format!("two selects on at {}", us(t)))?;
        match (cur, sel) {
            (None, 0) => {}
            (None, _) => cur = Some((t, sel.trailing_zeros() as usize, segs)),
            (Some((t0, d, sg)), _) => {
                if sel == 0 {
                    on.push((t0, t, d, sg));
                    cur = None;
                } else {
                    check(sel.trailing_zeros() as usize == d, || format!("select changes from digit {d} to another without a gap at {}", us(t)))?;
                    check(segs == sg, || format!("segments change while digit {d} is on, at {}", us(t)))?;
                }
            }
        }
    }
    check(!on.is_empty() && on[0].0 >= first, || "a digit is on before the first word".into())?;
    for p in &on {
        let len = p.1 - p.0;
        check((57_000..=63_000).contains(&len), || format!("digit {} on for {} at {}", p.2, us(len), us(p.0)))?;
    }
    for w in on.windows(2) {
        let gap = w[1].0 - w[0].1;
        check((10 * US..=50 * US).contains(&gap), || format!("{} with no digit on at {}", us(gap), us(w[0].1)))?;
        check(w[1].2 == (w[0].2 + 1) % 4, || format!("digit {} after digit {}", w[1].2, w[0].2))?;
    }
    check(on[0].2 == 0, || "the first digit shown is not digit 0".into())?;
    // Content: image A from the start, image B from a digit 0 after `second`.
    if std::env::var_os("R3_DEBUG").is_some() { println!("{:?}", &on[..8.min(on.len())]); }
    let switch = on.iter().position(|p| p.3 != IMAGES[0][p.2]).unwrap_or(on.len());
    check(switch < on.len() && on[switch].2 == 0 && on[switch].0 >= second, || format!("the second word is not shown from a digit 0 after it came (period {switch})"))?;
    check(switch >= 8, || "the first word was not shown for two whole turns".into())?;
    for p in &on[switch..] {
        check(p.3 == IMAGES[1][p.2], || format!("digit {} shows {:02x}, expected {:02x}", p.2, p.3, IMAGES[1][p.2]))?;
    }
    check(on.len() - switch >= 8, || "the second word was not shown for two whole turns".into())
}
