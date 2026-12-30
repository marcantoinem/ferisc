//! ARM TPIU formatted trace on SWO (output GPIO 8), read by sigrok's uart and
//! arm_tpiu decoders, one run per trace source.

use super::*;

fn data() -> Vec<(u8, u8)> {
    let mut d = Vec::new();
    let text = b"ferisc trace";
    for (i, &b) in text.iter().enumerate() {
        d.push((1, b));
        if i % 3 == 1 {
            d.push((2, i as u8 * 17 + 1));
        }
        if i % 5 == 4 {
            d.push((0x6F, 0xA0 | i as u8));
            d.push((0x6F, 0x50 | i as u8));
        }
    }
    d.extend([(3, 0xFF), (3, 0x01), (3, 0x7F), (1, b'!')]);
    d
}

pub fn judge(entry: &Entry, frames: fn(&[(u8, u8)]) -> Vec<u32>) -> Verdict {
    let d = data();
    run(|h| {
        start(h, entry);
        let lines = capture(h, vec![output(0)]);
        h.ticks(150 * US);
        // Two batches with a pause between them: sync packets must fill it.
        let half = d.len() / 2;
        serve(h, &frames(&d[..half]), 500 * US);
        serve(h, &frames(&d[half..]), 1000 * US);
        let s = lines.borrow();
        // UART timing: every edge inside a byte within 1 % of the bit grid
        // from its start bit, and no pause longer than 5 us between bytes once
        // sending started.
        let e = edges(&s, 0);
        check(e[0].1, || "SWO is not high before the first byte".into())?;
        let mut k = 1;
        let mut bytes = Vec::new();
        let mut last_stop: Option<usize> = None;
        while k < e.len() {
            let t0 = e[k].0;
            if let Some(stop) = last_stop {
                check(t0 - stop <= 5 * US, || format!("SWO idle for {} at {}", us(t0 - stop), us(stop)))?;
            }
            let mut j = k + 1;
            while j < e.len() && e[j].0 < t0 + 950 * US / 100 {
                let off = e[j].0 - t0;
                let n = (off + US / 2) / US;
                let err = off.abs_diff(n * US);
                check(err * 100 <= n * US, || format!("edge at {} is {} off the bit grid", us(e[j].0), us(err)))?;
                j += 1;
            }
            check(level(&s, t0 + 950 * US / 100, 0), || format!("no stop bit for the byte at {}", us(t0)))?;
            bytes.push((0..8).fold(0u8, |v, b| v | u8::from(level(&s, t0 + (3 + 2 * b) * US / 2, 0)) << b));
            last_stop = Some(t0 + 10 * US);
            k = j;
            if k < e.len() && e[k].1 {
                k += 1;
            }
        }
        // Sync packets, then frames and sync packets only.
        const SYNC: [u8; 4] = [0xFF, 0xFF, 0xFF, 0x7F];
        check(bytes.starts_with(&SYNC), || format!("the first bytes are {:02x?}, not a sync packet", &bytes[..4.min(bytes.len())]))?;
        let (mut i, mut frames_seen, mut sync_after_frame) = (0, 0, false);
        while i < bytes.len() {
            if bytes[i..].starts_with(&SYNC) || (bytes.len() - i < 4 && SYNC.starts_with(&bytes[i..])) {
                sync_after_frame |= frames_seen > 0;
                i += 4;
            } else {
                check(i + 16 <= bytes.len(), || format!("{} bytes at the end are neither a frame nor a sync packet", bytes.len() - i))?;
                frames_seen += 1;
                i += 16;
            }
        }
        check(sync_after_frame, || "no sync packet while no word was waiting between frames".into())?;
        for id in [1u8, 2, 3, 0x6F] {
            let want: Vec<String> = d.iter().filter(|x| x.0 == id).map(|x| format!("0x{:02x}", x.1)).collect();
            let got: Vec<String> = sigrok(
                &format!("arm_tpiu_{id}"),
                &s,
                60_000_000,
                &format!("uart:rx=0:baudrate=1000000,arm_tpiu:stream={id}"),
                "arm_tpiu=data-vals",
            );
            check(got == want, || format!("stream {id}: {got:?}, expected {want:?}"))?;
        }
        Ok(())
    })
}
