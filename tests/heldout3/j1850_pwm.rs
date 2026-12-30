//! SAE J1850 PWM: BUS+ on output GPIO 8, BUS- on output GPIO 9.

use super::*;

const FRAMES: [&[u8]; 2] = [&[0x61, 0x6A, 0xF1, 0x01, 0x00], &[0x41, 0x6B, 0x10, 0x41, 0x00, 0xBE, 0x1F]];

fn crc(bytes: &[u8]) -> u8 {
    let mut c = 0xFFu8;
    for &b in bytes {
        c ^= b;
        for _ in 0..8 {
            c = if c & 0x80 != 0 { c << 1 ^ 0x1D } else { c << 1 };
        }
    }
    !c
}

pub fn judge(entry: &Entry, frame: fn(&[u8]) -> Vec<u32>) -> Verdict {
    run(|h| {
        start(h, entry);
        let lines = capture(h, vec![output(0), output(1)]);
        h.ticks(200 * US);
        let mut words = Vec::new();
        for f in FRAMES {
            words.extend(frame(f));
        }
        // Corrected after the first run: 1 ms after the last word was too
        // short when all the words fit in the TX FIFO at once.
        serve(h, &words, 4000 * US);
        let s = lines.borrow();
        // The two wires switch together: BUS- may lag BUS+ by 1 clock.
        for (i, w) in s.iter().enumerate() {
            let (p, m) = (w & 1 == 1, w >> 1 & 1 == 1);
            if p == m {
                let next = s.get(i + 1).copied().unwrap_or(*w);
                let prev = if i > 0 { s[i - 1] } else { *w };
                check(next & 3 != *w & 3 || prev & 3 != *w & 3, || format!("BUS+ and BUS- equal at {}", us(i)))?;
            }
        }
        check(s[0] & 3 == 2, || "the bus is not passive at the start".into())?;
        let e = edges(&s, 0);
        if std::env::var_os("R3_DEBUG").is_some() { println!("{:?}", e.iter().take(30).map(|x| (x.0 / US, x.1)).collect::<Vec<_>>()); println!("len {}", s.len() / US); }
        // Active phases: (start, length).
        let mut act = Vec::new();
        for (k, &(t, v)) in e.iter().enumerate() {
            if v {
                let end = e.get(k + 1).map(|x| x.0).ok_or("the bus stays active")?;
                act.push((t, end - t));
            }
        }
        let near = |x: usize, n: usize, tol: usize| x + tol * US >= n * US && x <= (n + tol) * US;
        let mut got: Vec<Vec<u8>> = Vec::new();
        let mut k = 0;
        while k < act.len() {
            let (t, len) = act[k];
            check(near(len, 32, 1), || format!("expected SOF at {}, active for {}", us(t), us(len)))?;
            if k > 0 {
                let prev_end = act[k - 1].0 + act[k - 1].1;
                check(t - prev_end >= 72 * US, || format!("passive for {} before the SOF at {}", us(t - prev_end), us(t)))?;
            }
            let mut period_from = (t, 48);
            let mut bits = Vec::new();
            k += 1;
            while k < act.len() {
                let (t2, len2) = act[k];
                if t2 - period_from.0 > 50 * US {
                    break;
                }
                check(near(t2 - period_from.0, period_from.1, 1), || format!("bit at {} starts {} after the last one", us(t2), us(t2 - period_from.0)))?;
                let b = if near(len2, 8, 1) {
                    true
                } else if near(len2, 16, 1) {
                    false
                } else {
                    return Err(format!("bit at {} active for {}", us(t2), us(len2)));
                };
                bits.push(b);
                period_from = (t2, 24);
                k += 1;
            }
            // The last bit's own bit time ends passive: check its passive phase.
            let end = period_from.0 + act[k - 1].1;
            check(s.len() > end + 23 * US, || "the capture ends inside a frame".into())?;
            check(bits.len() % 8 == 0 && !bits.is_empty(), || format!("frame at {} has {} bits", us(t), bits.len()))?;
            got.push(bits.chunks(8).map(|c| c.iter().fold(0u8, |v, &b| v << 1 | u8::from(b))).collect());
        }
        let want: Vec<Vec<u8>> = FRAMES
            .iter()
            .map(|f| {
                let mut v = f.to_vec();
                v.push(crc(f));
                v
            })
            .collect();
        check(got == want, || format!("frames {got:02x?}, expected {want:02x?}"))
    })
}
