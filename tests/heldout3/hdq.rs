//! HDQ host: a battery gauge model on GPIO 0 (open drain).

use super::*;

/// (word, expected RX word if a read).
const STEPS: [(u32, Option<u32>); 6] = [
    (0x02, Some(0x5C)),
    (0x80 | 0x10 | 0xA5 << 8, None),
    (0x10, Some(0xA5)),
    (0x7F, Some(0xE1)),
    (0x80 | 0x7F | 0x00 << 8, None),
    (0x7F, Some(0x00)),
];

pub fn judge(entry: &Entry) -> Verdict {
    run(|h| {
        let fault: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let done = Rc::new(RefCell::new(0usize));
        let (err, count) = (fault.clone(), done.clone());
        let mut mem = [0u8; 128];
        mem[0x02] = 0x5C;
        mem[0x7F] = 0xE1;
        // Answer delays after the R/W bit's falling edge, in clocks.
        let answer_after = [190 * US + 30, 600 * US, 940 * US, 300 * US];
        let mut reads = 0usize;
        let mut prev = true;
        let mut fell = 0u64;
        let mut last_bit_fall: Option<u64> = None;
        let mut rose = 0u64;
        let mut bits: Vec<bool> = Vec::new();
        let mut in_break = false;
        // The gauge's own answer: (start, low until, end) per bit.
        let mut answer: Vec<(u64, u64)> = Vec::new();
        let mut answer_end = 0u64;
        let mut armed = false;
        h.external = Some(Box::new(move |chip, t| {
            let mut fail = |m: String| {
                if err.borrow().is_none() {
                    *err.borrow_mut() = Some(m);
                }
            };
            let host_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            let gauge_low = answer.iter().any(|&(a, b)| t >= a && t < b);
            if host_low && t < answer_end {
                fail(format!("the host pulls the line at {} while the gauge answers", us(t as usize)));
            }
            let level = !(host_low || gauge_low);
            armed |= level;
            if armed && !gauge_low && t > answer_end {
                let tu = |x: u64| x as usize;
                if prev && !level {
                    if let Some(lf) = last_bit_fall {
                        let gap = t - lf;
                        if !in_break && !bits.is_empty() && !(190 * US as u64..=300 * US as u64).contains(&gap) {
                            fail(format!("bit at {} starts {} after the last one", us(tu(t)), us(tu(gap))));
                        }
                    }
                    fell = t;
                }
                if !prev && level {
                    let low = t - fell;
                    if low >= 190 * US as u64 {
                        if low > 400 * US as u64 {
                            fail(format!("break low for {}", us(tu(low))));
                        }
                        if !bits.is_empty() {
                            fail(format!("break at {} after {} bits", us(tu(fell)), bits.len()));
                        }
                        in_break = true;
                        bits.clear();
                    } else {
                        if in_break {
                            let high = fell - rose;
                            if !(40 * US as u64..=100 * US as u64).contains(&high) {
                                fail(format!("high for {} after the break", us(tu(high))));
                            }
                            in_break = false;
                        } else if bits.is_empty() {
                            fail(format!("a bit at {} without a break", us(tu(fell))));
                        }
                        let b = if (32 * US as u64..=50 * US as u64).contains(&low) {
                            true
                        } else if (86 * US as u64..=145 * US as u64).contains(&low) {
                            false
                        } else {
                            fail(format!("a bit low for {} at {}", us(tu(low)), us(tu(fell))));
                            false
                        };
                        bits.push(b);
                        last_bit_fall = Some(fell);
                        let v = |r: std::ops::Range<usize>| bits[r].iter().rev().fold(0u8, |v, &b| v << 1 | u8::from(b));
                        if bits.len() == 8 && !bits[7] {
                            // A read: answer.
                            let addr = v(0..7) as usize;
                            let byte = mem[addr];
                            let mut s: u64 = fell + answer_after[reads % answer_after.len()] as u64;
                            reads += 1;
                            answer.clear();
                            for k in 0..8 {
                                let low = if byte >> k & 1 == 1 { 40 } else { 110 };
                                answer.push((s, s + (low * US) as u64));
                                s += (205 * US) as u64;
                            }
                            answer_end = answer.last().unwrap().1;
                            bits.clear();
                            *count.borrow_mut() += 1;
                            last_bit_fall = None;
                        } else if bits.len() == 16 {
                            mem[v(0..7) as usize] = v(8..16);
                            bits.clear();
                            *count.borrow_mut() += 1;
                            last_bit_fall = None;
                        }
                    }
                    rose = t;
                }
                if t >= answer_end && answer_end > 0 && !level && prev && t - answer_end < 250 * US as u64 {
                    fail(format!("break {} after the answer ended", us(tu(t - answer_end))));
                }
            }
            prev = level;
            chip.uio_in = (chip.uio_in & !1) | u8::from(level);
        }));
        start(h, entry);
        let words: Vec<u32> = STEPS.iter().map(|s| s.0).collect();
        let rx = serve(h, &words, 30_000 * US);
        if let Some(m) = fault.borrow().clone() {
            return Err(m);
        }
        check(*done.borrow() == STEPS.len(), || format!("{} of {} commands seen", done.borrow(), STEPS.len()))?;
        let want: Vec<u32> = STEPS.iter().filter_map(|s| s.1).collect();
        check(rx == want, || format!("RX {rx:02x?}, expected {want:02x?}"))
    })
}
