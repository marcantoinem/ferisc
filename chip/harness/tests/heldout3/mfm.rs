//! MFM write data on output GPIO 8: pulses on a 1 us cell grid.

use super::*;

const CELL: usize = US;
const GROUPS: [&[u32]; 2] = [
    &[0x100, 0x100, 0x100, 0xFE, 0x01, 0x02, 0x00, 0x02],
    &[0x100, 0x100, 0x100, 0xFB, 0x68, 0x69, 0xFF, 0x00, 0x80],
];

#[derive(Debug, PartialEq, Clone, Copy)]
enum Token {
    Mark,
    Byte(u8),
}

pub fn judge(entry: &Entry) -> Verdict {
    run(|h| {
        start(h, entry);
        let lines = capture(h, vec![output(0)]);
        h.ticks(100 * US);
        serve(h, GROUPS[0], 300 * US);
        serve(h, GROUPS[1], 300 * US);
        let s = lines.borrow();
        let e = edges(&s, 0);
        check(!e[0].1, || "the line is not low before writing".into())?;
        let mut rises = Vec::new();
        for (k, &(t, v)) in e.iter().enumerate() {
            if v {
                let end = e.get(k + 1).map(|x| x.0).ok_or("the line stays high")?;
                let w = end - t;
                check((12..=24).contains(&w), || format!("pulse at {} lasts {}", us(t), us(w)))?;
                rises.push(t);
            }
        }
        if std::env::var_os("R3_DEBUG").is_some() { println!("{:?}", rises.iter().take(40).map(|&t| (t as f64 - rises[0] as f64) / 60.0).collect::<Vec<_>>()); }
        check(rises.len() > 100, || format!("only {} pulses", rises.len()))?;
        // The first pulse is cell 1 of the first sync mark.
        let base = rises[0] as i64 - CELL as i64;
        let mut cells = Vec::new();
        for &t in &rises {
            let off = t as i64 - base;
            let n = (off + CELL as i64 / 2) / CELL as i64;
            let err = off - n * CELL as i64;
            check(err.abs() <= 3, || format!("pulse at {} is {} ns off the cell grid", us(t), err * 1000 / US as i64))?;
            let n = n as usize;
            cells.resize(n, false);
            cells.push(true);
        }
        let tokens = decode(&cells)?;
        // Expected: group 1, filler, group 2, filler; filler only between.
        let mut i = 0;
        for (g, group) in GROUPS.iter().enumerate() {
            if g > 0 {
                let n = tokens[i..].iter().take_while(|&&t| t == Token::Byte(0x4E)).count();
                check(n > 0, || "no 0x4E filler while the FIFO was empty".into())?;
                i += n;
            }
            for &w in group.iter() {
                let want = if w & 0x100 != 0 { Token::Mark } else { Token::Byte(w as u8) };
                check(tokens.get(i) == Some(&want), || format!("token {i} is {:?}, expected {want:?} (all: {tokens:02x?})", tokens.get(i)))?;
                i += 1;
            }
        }
        check(tokens[i..].iter().all(|&t| t == Token::Byte(0x4E)) && tokens.len() - i > 3, || format!("after the data: {:02x?}", &tokens[i..]))
    })
}

/// Reads marks and bytes out of the cells, checking every clock cell.
fn decode(c: &[bool]) -> Result<Vec<Token>, String> {
    let mark: Vec<bool> = (0..16).rev().map(|k| 0x4489 >> k & 1 == 1).collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut prev = false;
    while i + 16 <= c.len() {
        if c[i..i + 16] == mark[..] {
            out.push(Token::Mark);
            prev = true;
            i += 16;
            continue;
        }
        let mut byte = 0u8;
        for k in 0..8 {
            let (clk, d) = (c[i + 2 * k], c[i + 2 * k + 1]);
            check(clk == (!prev && !d), || format!("wrong clock cell at cell {} (byte {})", i + 2 * k, out.len()))?;
            byte = byte << 1 | u8::from(d);
            prev = d;
        }
        out.push(Token::Byte(byte));
        i += 16;
    }
    Ok(out)
}
