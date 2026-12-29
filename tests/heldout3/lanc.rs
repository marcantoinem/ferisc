//! LANC controller: a camera model that paces GPIO 0 (open drain), reads
//! bytes 0 and 1 from the controller and sends bytes 2 to 7.

use super::*;

const BIT: u64 = 104 * US as u64;

#[derive(Default)]
struct Log {
    /// (start of the frame, bytes 0 and 1 the controller wrote, bytes 4-7).
    frames: Vec<(u64, u8, u8, u32)>,
    fault: Option<String>,
}

pub fn judge(entry: &Entry) -> Verdict {
    run(|h| {
        let log = Rc::new(RefCell::new(Log::default()));
        let lg = log.clone();
        // The camera's schedule, computed frame by frame.
        let mut frame_start = 2000 * US as u64;
        let mut frame_n = 0u32;
        let gaps = [200u64, 400, 300, 250, 350, 220, 390];
        // Byte k of the current frame: start time.
        let mut starts: Vec<u64> = Vec::new();
        let mut bytes = [0u8; 8];
        let mut written = [0u8; 2];
        let mut pulled_since: Option<u64> = None;
        let mut armed = false;
        h.external = Some(Box::new(move |chip, t| {
            let mut l = lg.borrow_mut();
            let mut fail = |l: &mut Log, m: String| {
                if l.fault.is_none() {
                    l.fault = Some(m);
                }
            };
            if starts.is_empty() || t >= starts[7] + 9 * BIT + 5500 * US as u64 {
                if !starts.is_empty() {
                    l.frames.push((starts[0], written[0], written[1], u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]])));
                    frame_start = starts[7] + 9 * BIT + 5500 * US as u64;
                    frame_n += 1;
                }
                starts.clear();
                let mut at = frame_start;
                for k in 0..8 {
                    starts.push(at);
                    at += 9 * BIT + gaps[(k + frame_n as usize) % gaps.len()] * US as u64;
                }
                bytes = [0, 0, 0x5A, 0xA5, 0x10 + frame_n as u8, 0x20, 0x30 ^ frame_n as u8, 0xF0];
                written = [0, 0];
            }
            let host_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            armed |= !host_low;
            // Where are we: byte k, bit b (-1 = start bit), or a gap.
            let mut cam_low = false;
            let mut slot: Option<(usize, i64, u64)> = None; // byte, bit, start of the bit
            for (k, &s) in starts.iter().enumerate() {
                if t >= s && t < s + 9 * BIT {
                    let b = ((t - s) / BIT) as i64 - 1;
                    slot = Some((k, b, s + (b + 1) as u64 * BIT));
                    cam_low = b < 0 || (k >= 2 && bytes[k] >> b & 1 == 1);
                }
            }
            if armed {
                let may_pull = matches!(slot, Some((k, b, _)) if k < 2 && b >= 0);
                if host_low && !may_pull {
                    fail(&mut l, format!("the controller pulls the line at {} outside the data bits of bytes 0 and 1", us(t as usize)));
                }
                if let Some((k, b, bs)) = slot {
                    if k < 2 && b >= 0 {
                        if host_low && pulled_since.is_none() {
                            if t - bs > 10 * US as u64 {
                                fail(&mut l, format!("byte {k} bit {b}: pulled {} after the bit started", us((t - bs) as usize)));
                            }
                            pulled_since = Some(t);
                        }
                        if !host_low && pulled_since.is_some() {
                            let end = bs + BIT;
                            // Corrected after the first run: the sheet asks for
                            // the release no earlier than 10 us before the end
                            // (the sealed judge asked for it 10 us before at least).
                            if end - t > 10 * US as u64 {
                                fail(&mut l, format!("byte {k} bit {b}: released {} before the bit ended", us((end - t) as usize)));
                            }
                            if t - pulled_since.unwrap() < BIT - 20 * US as u64 {
                                fail(&mut l, format!("byte {k} bit {b}: pulled for only {}", us((t - pulled_since.unwrap()) as usize)));
                            }
                            written[k] |= 1 << b;
                            pulled_since = None;
                        }
                    }
                }
                if !host_low {
                    pulled_since = None;
                }
            }
            let line = !(host_low || cam_low);
            chip.uio_in = (chip.uio_in & !1) | u8::from(line);
        }));
        start(h, entry);
        let frame_len = 30_000 * US / 2;
        h.ticks(frame_len); // a frame or so without commands
        let pushes = [(0x18u8, 0x33u8), (0x18, 0x34), (0x28, 0x5B)];
        let mut rx = Vec::new();
        let mut pushed_at = Vec::new();
        for (k, &(b0, b1)) in pushes.iter().enumerate() {
            pushed_at.push(h.cycle);
            rx.extend(serve(h, &[u32::from(b0) | u32::from(b1) << 8], if k == 1 { 3 * frame_len } else { 2 * frame_len }));
        }
        rx.extend(serve(h, &[], 2 * frame_len));
        let l = log.borrow();
        if let Some(m) = l.fault.clone() {
            return Err(m);
        }
        let with_cmd: Vec<&(u64, u8, u8, u32)> = l.frames.iter().filter(|f| f.1 != 0 || f.2 != 0).collect();
        check(with_cmd.len() == pushes.len(), || format!("{} frames carried a command, {} were pushed: {:02x?}", with_cmd.len(), pushes.len(), l.frames))?;
        for (k, (f, &(b0, b1))) in with_cmd.iter().zip(pushes.iter()).enumerate() {
            check((f.1, f.2) == (b0, b1), || format!("command {k}: frame wrote {:02x} {:02x}, expected {b0:02x} {b1:02x}", f.1, f.2))?;
            // The first or second frame starting after the push.
            let after: Vec<u64> = l.frames.iter().map(|x| x.0).filter(|&s| s > pushed_at[k]).take(2).collect();
            check(after.contains(&f.0), || format!("command {k} was written in a frame starting at {}, not one of the first two after it was pushed", us(f.0 as usize)))?;
        }
        let want: Vec<u32> = with_cmd.iter().map(|f| f.3).collect();
        check(rx == want, || format!("RX {rx:08x?}, expected {want:08x?}"))
    })
}
