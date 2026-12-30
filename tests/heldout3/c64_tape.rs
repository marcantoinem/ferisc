//! Commodore 64 tape: the write line on output GPIO 8.

use super::*;

const DATA: [u8; 6] = [0x03, 0x01, 0x08, 0x43, 0x36, 0x34];
const S: usize = 352 * US;
const M: usize = 512 * US;
const L: usize = 672 * US;

pub fn judge(entry: &Entry, block: fn(&[u8]) -> Vec<u32>) -> Verdict {
    run(|h| {
        start(h, entry);
        let lines = capture(h, vec![output(0)]);
        h.ticks(1000 * US);
        serve(h, &block(&DATA), 2000 * US);
        // The whole block takes about 100 ms; wait for it.
        let mut rest = 0;
        while rest < 200 && !done(&lines.borrow()) {
            h.ticks(1000 * US);
            rest += 1;
        }
        let all = lines.borrow();
        // The program's first step may come up to 100 us after enabling.
        let first_high = all.iter().position(|&w| w & 1 == 1).unwrap_or(all.len());
        check(first_high <= 100 * US, || "the line is not high before the first word".into())?;
        let s = &all[first_high..];
        let pulses = pulses(s)?;
        decode(&pulses)
    })
}

/// True once the line has been high for 5 ms after some pulses.
fn done(s: &[u16]) -> bool {
    let e = edges(s, 0);
    e.len() > 2 && e.last().unwrap().1 && s.len() - e.last().unwrap().0 > 5000 * US
}

/// The pulses, from falling edge to falling edge: 'S', 'M', 'L'. The last
/// pulse has no falling edge after it: its low half decides.
fn pulses(s: &[u16]) -> Result<Vec<char>, String> {
    let e = edges(s, 0);
    if std::env::var_os("R3_DEBUG").is_some() { println!("{:?}", &e[..6.min(e.len())]); }
    check(e[0].1, || "the line is not high at the start".into())?;
    let falls: Vec<usize> = e.iter().filter(|x| !x.1).map(|x| x.0).collect();
    check(!falls.is_empty(), || "no pulse".into())?;
    let mut out = Vec::new();
    let class = |len: usize| -> Option<char> {
        [(S, 'S'), (M, 'M'), (L, 'L')].iter().find(|(n, _)| len * 100 >= n * 98 && len * 100 <= n * 102).map(|x| x.1)
    };
    for (i, &f) in falls.iter().enumerate() {
        let rise = e.iter().find(|x| x.0 > f).map(|x| x.0).ok_or("the line stays low")?;
        let low = rise - f;
        let c = if let Some(&next) = falls.get(i + 1) {
            let len = next - f;
            let c = class(len).ok_or_else(|| format!("a pulse of {} at {}", us(len), us(f)))?;
            check(low * 100 >= len * 45 && low * 100 <= len * 55, || format!("pulse at {} low for {} of {}", us(f), us(low), us(len)))?;
            c
        } else {
            class(2 * low).ok_or_else(|| format!("last pulse low for {}", us(low)))?
        };
        out.push(c);
    }
    Ok(out)
}

fn decode(p: &[char]) -> Verdict {
    let leader = p.iter().take_while(|&&c| c == 'S').count();
    check(leader >= 64, || format!("leader of {leader} short pulses"))?;
    let mut i = leader;
    let mut bytes = Vec::new();
    loop {
        check(i + 2 <= p.len(), || "the block ends without an end-of-data marker".into())?;
        match (p[i], p[i + 1]) {
            ('L', 'S') => {
                i += 2;
                break;
            }
            ('L', 'M') => {}
            (a, b) => return Err(format!("pulses {a}{b} where a byte or end marker should start (pulse {i})")),
        }
        check(i + 20 <= p.len(), || "a byte is cut short".into())?;
        let mut bits = Vec::new();
        for k in 0..9 {
            bits.push(match (p[i + 2 + 2 * k], p[i + 3 + 2 * k]) {
                ('S', 'M') => false,
                ('M', 'S') => true,
                (a, b) => return Err(format!("pulses {a}{b} as a bit (pulse {})", i + 2 + 2 * k)),
            });
        }
        let byte = (0..8).fold(0u8, |v, k| v | u8::from(bits[k]) << k);
        check(bits[8] == (byte.count_ones() % 2 == 0), || format!("byte {byte:02x}: wrong parity bit"))?;
        bytes.push(byte);
        i += 20;
    }
    check(i == p.len(), || format!("{} pulses after the end marker", p.len() - i))?;
    let mut want: Vec<u8> = (0x81..=0x89).rev().collect();
    want.extend(DATA);
    want.push(DATA.iter().fold(0, |a, b| a ^ b));
    check(bytes == want, || format!("bytes {bytes:02x?}, expected {want:02x?}"))
}
