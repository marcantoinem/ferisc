//! WS2801 strip: DATA output GPIO 8, CLK output GPIO 9.

use super::*;

/// Two frames of 3 and 2 LEDs.
const FRAMES: [&[u32]; 2] = [&[0xFF0000, 0x00FF00, 0x0000FF], &[0x123456, 0xA5C3E1]];

pub fn judge(entry: &Entry) -> Verdict {
    let mut verdict = Ok(());
    with_chip(|mut h| {
        let lines = capture(&mut h, vec![output(0), output(1)]);
        start(&mut h, entry);
        let words: Vec<u32> = FRAMES
            .iter()
            .flat_map(|f| f.iter().enumerate().map(move |(i, &c)| c | u32::from(i + 1 == f.len()) << 24))
            .collect();
        serve(&mut h, &words, 1500 * US);
        let s = lines.borrow();
        verdict = check_lines(&s).and_then(|()| {
            let text = sigrok("r3_rgb_led_spi", &s, 60_000_000, "spi:clk=1:mosi=0:cpol=0:cpha=0,rgb_led_spi", "rgb_led_spi");
            let want: Vec<String> = FRAMES.iter().flat_map(|f| f.iter().map(|c| format!("#{c:06x}"))).collect();
            check(text == want, || format!("sigrok rgb_led_spi read {text:?}, expected {want:?}"))
        });
    })
    .map_err(|e| e.to_string())?;
    verdict
}

fn check_lines(s: &[u16]) -> Verdict {
    let clk = edges(s, 1);
    let data = edges(s, 0);
    check(!clk[0].1, || "CLK not low at start".into())?;
    let mut frames: Vec<Vec<bool>> = vec![vec![]];
    let mut last_rise: Option<usize> = None;
    let mut last_fall = 0;
    for w in clk.windows(2) {
        let (t0, v0) = w[0];
        let (t1, _) = w[1];
        let width = t1 - t0;
        if v0 {
            check(width >= 15, || format!("CLK high for {} at {}", us(width), us(t0)))?;
            continue;
        }
        // CLK low from t0 to t1, then rises at t1.
        if t0 > 0 && last_rise.is_some() {
            check(width >= 15, || format!("CLK low for {} at {}", us(width), us(t0)))?;
            if width >= 500 * US {
                frames.push(vec![]);
            } else {
                check(width <= 400 * US, || format!("CLK low for {} inside a frame (neither a bit nor a latch)", us(width)))?;
            }
        }
        if let Some(r) = last_rise {
            check(t1 - r >= 30, || format!("CLK rising edges {} apart (over 2 MHz)", us(t1 - r)))?;
        }
        // DATA stable from 1 clock before to 1 clock after the rise.
        let moved = data.iter().any(|&(t, _)| t > 0 && t + 1 >= t1 && t <= t1 + 1);
        check(!moved, || format!("DATA changes at the rising edge of CLK at {}", us(t1)))?;
        frames.last_mut().unwrap().push(level(s, t1, 0));
        last_rise = Some(t1);
        last_fall = t1;
    }
    let _ = last_fall;
    let tail = s.len() - clk.last().unwrap().0;
    check(!clk.last().unwrap().1 && tail >= 500 * US, || "no latch after the last frame".into())?;
    let got: Vec<Vec<u32>> = frames
        .iter()
        .map(|bits| bits.chunks(24).map(|c| c.iter().fold(0u32, |v, &b| v << 1 | u32::from(b))).collect())
        .collect();
    let want: Vec<Vec<u32>> = FRAMES.iter().map(|f| f.to_vec()).collect();
    check(frames.iter().all(|f| f.len() % 24 == 0) && got == want, || format!("frames read on the pins {got:06x?}, expected {want:06x?}"))
}
