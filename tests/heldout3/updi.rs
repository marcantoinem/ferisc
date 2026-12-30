//! UPDI programmer: a device model on GPIO 0 (open drain): BREAK, 8E2 frames
//! at 100 kbit/s, answers after 2 to 128 bit times.

use super::*;

pub struct Host {
    pub command: fn(bool, &[u8], usize) -> Vec<u32>,
    pub received: fn(&[u32]) -> Vec<Option<u8>>,
}

const BIT: u64 = 600;

/// An answer of the device: (byte, delay in bit times, good parity).
type Answer = (u8, u64, bool);

fn commands() -> Vec<(bool, Vec<u8>, Vec<Answer>)> {
    vec![
        (true, vec![0x55, 0x80], vec![(0x30, 2, true)]),
        (false, vec![0x55, 0xC3, 0x08], vec![]),
        (false, vec![0x55, 0x83], vec![(0x08, 128, true)]),
        (false, vec![0x55, 0x80], vec![(0x31, 40, false)]),
        (true, vec![0x55, 0x24, 0x00, 0x11], vec![(0x1E, 2, true), (0x93, 2, true), (0x0B, 7, true)]),
    ]
}

#[derive(Default)]
struct Shared {
    /// Bytes the device heard (`None`: a BREAK), in order.
    heard: Vec<Option<u8>>,
    /// Bytes of the current command still to come, then its answers.
    expect: usize,
    answers: Vec<Answer>,
    fault: Option<String>,
}

pub fn judge(entry: &Entry, host: Host) -> Verdict {
    run(|h| {
        let shared = Rc::new(RefCell::new(Shared::default()));
        let sh = shared.clone();
        let mut prev = true;
        let mut armed = false;
        // A frame of the programmer being received: its start.
        let mut frame: Option<u64> = None;
        let mut bits: Vec<bool> = Vec::new();
        let mut low_from: Option<u64> = None; // a BREAK in progress
        let mut high_from = 0u64;
        let mut after_break = false;
        // The device's frames: (start, 12 bits).
        let mut sending: Vec<(u64, Vec<bool>)> = Vec::new();
        let mut quiet_until = 0u64;
        h.external = Some(Box::new(move |chip, t| {
            let mut s = sh.borrow_mut();
            let mut fail = |s: &mut Shared, m: String| {
                if s.fault.is_none() {
                    s.fault = Some(m);
                }
            };
            let host_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            let was = armed;
            armed |= !host_low;
            let dev_low = sending.iter().any(|(st, b)| t >= *st && t < st + 12 * BIT && !b[((t - st) / BIT) as usize]);
            let line = !(host_low || dev_low);
            if was {
                if host_low && t < quiet_until {
                    fail(&mut s, format!("the programmer drives UPDI at {} while the device may answer", us(t as usize)));
                }
                if t >= quiet_until && !sending.is_empty() {
                    sending.clear();
                }
                if !dev_low && sending.iter().all(|(st, _)| t < *st || t >= st + 12 * BIT) {
                    if let Some(from) = low_from {
                        if line {
                            let low = t - from;
                            if !(900 * US as u64..=1500 * US as u64).contains(&low) {
                                fail(&mut s, format!("BREAK low for {}", us(low as usize)));
                            }
                            s.heard.push(None);
                            low_from = None;
                            after_break = true;
                            high_from = t;
                        }
                    } else if let Some(st) = frame {
                        let off = t - st;
                        if line != prev && off % BIT != 0 {
                            let n = (off + BIT / 2) / BIT;
                            if off.abs_diff(n * BIT) * 1000 > n * BIT * 15 {
                                fail(&mut s, format!("edge at {}: {} off the bit grid of the frame at {}", us(t as usize), us(off.abs_diff(n * BIT) as usize), us(st as usize)));
                            }
                        }
                        if off % BIT == BIT / 2 {
                            bits.push(line);
                            if bits.len() == 12 {
                                frame = None;
                                if bits.iter().all(|&b| !b) {
                                    // Still low through the stop bits: a BREAK.
                                    low_from = Some(st);
                                } else {
                                    let byte = (0..8).fold(0u8, |v, k| v | u8::from(bits[1 + k]) << k);
                                    let parity_ok = bits[9] == (byte.count_ones() % 2 == 1);
                                    if bits[0] || !parity_ok || !bits[10] || !bits[11] {
                                        fail(&mut s, format!("bad frame at {}: start {}, byte {byte:02x}, parity {}, stops {} {}", us(st as usize), bits[0], bits[9], bits[10], bits[11]));
                                    }
                                    s.heard.push(Some(byte));
                                    if s.expect > 0 {
                                        s.expect -= 1;
                                        if s.expect == 0 {
                                            // Answers: start after the last stop bit.
                                            let mut at = st + 12 * BIT;
                                            for &(b, delay, good) in &s.answers {
                                                at += delay * BIT;
                                                let mut f = vec![false];
                                                f.extend((0..8).map(|k| b >> k & 1 == 1));
                                                f.push((b.count_ones() % 2 == 1) == good);
                                                f.extend([true, true]);
                                                sending.push((at, f));
                                                at += 12 * BIT;
                                            }
                                            quiet_until = if s.answers.is_empty() { 0 } else { at };
                                        }
                                    } else {
                                        fail(&mut s, format!("an unexpected byte {byte:02x} at {}", us(st as usize)));
                                    }
                                }
                            }
                        }
                    } else if prev && !line {
                        if after_break && t - high_from < 20 * US as u64 {
                            fail(&mut s, format!("high for only {} after the BREAK", us((t - high_from) as usize)));
                        }
                        after_break = false;
                        frame = Some(t);
                        bits.clear();
                    }
                }
            }
            prev = line;
            chip.uio_in = (chip.uio_in & !1) | u8::from(line);
        }));
        start(h, entry);
        h.ticks(50 * US);
        let mut results = Vec::new();
        for (brk, bytes, answers) in commands() {
            {
                let mut s = shared.borrow_mut();
                s.expect = bytes.len();
                s.answers = answers.clone();
            }
            let words = (host.command)(brk, &bytes, answers.len());
            let air = 1200 * US + bytes.len() * 12 * 10 * US + answers.iter().map(|a| (a.1 as usize + 12) * 10 * US).sum::<usize>();
            let rx = serve(h, &words, air + 300 * US);
            results.push((host.received)(&rx));
        }
        let s = shared.borrow();
        if let Some(m) = s.fault.clone() {
            return Err(m);
        }
        let mut want_heard = Vec::new();
        for (brk, bytes, _) in commands() {
            if brk {
                want_heard.push(None);
            }
            want_heard.extend(bytes.iter().map(|&b| Some(b)));
        }
        check(s.heard == want_heard, || format!("the device heard {:02x?}, expected {want_heard:02x?}", s.heard))?;
        for (k, ((_, _, answers), got)) in commands().iter().zip(results.iter()).enumerate() {
            let want: Vec<Option<u8>> = answers.iter().map(|&(b, _, good)| good.then_some(b)).collect();
            check(*got == want, || format!("command {k}: received {got:02x?}, expected {want:02x?}"))?;
        }
        Ok(())
    })
}
