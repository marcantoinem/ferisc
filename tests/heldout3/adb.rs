//! Apple Desktop Bus host: devices on GPIO 0 (open drain) that answer Talk
//! and take Listen commands.

use super::*;

pub struct Host {
    pub talk: fn(u8) -> Vec<u32>,
    pub listen: fn(u8, u16) -> Vec<u32>,
    pub answer: fn(&[u32]) -> Option<u16>,
}

/// (command, Listen data, expected answer of a Talk).
const STEPS: [(u8, Option<u16>, Option<u16>); 5] = [(0x2C, None, Some(0x1234)), (0x5C, None, None), (0x3B, Some(0x6201), None), (0x3F, None, Some(0x6201)), (0x2C, None, Some(0x1234))];

#[derive(Clone, Copy, PartialEq, Debug)]
enum St {
    /// Waiting for an attention (line high since `idle_from`).
    Idle,
    Attention,
    Sync,
    /// Host bits: count so far; Command = 8 bits + stop, Data = start + 16 + stop.
    Bits,
    /// The device answers until `busy_until`.
    Answer,
}

pub fn judge(entry: &Entry, host: Host) -> Verdict {
    run(|h| {
        let fault: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let err = fault.clone();
        let mut regs = std::collections::HashMap::new();
        regs.insert((2u8, 0u8), 0x1234u16);
        regs.insert((3, 3), 0x0301);
        let delays = [200u64, 165, 235, 190, 220];
        let mut st = St::Idle;
        let mut prev = true;
        let mut armed = false;
        let mut idle_from = 0u64;
        let mut fell = 0u64;
        let mut rose = 0u64;
        let mut bits: Vec<bool> = Vec::new();
        let mut want_bits = 9usize; // command: 8 + stop
        let mut command = 0u8;
        let mut listen = false;
        let mut stop_end = 0u64;
        let mut segments: Vec<(u64, u64)> = Vec::new(); // device low (from, to)
        let mut busy_until = 0u64;
        let mut n = 0usize;
        h.external = Some(Box::new(move |chip, t| {
            let mut fail = |m: String| {
                if err.borrow().is_none() {
                    *err.borrow_mut() = Some(m);
                }
            };
            let u = |x: u64| x * US as u64;
            let host_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            let dev_low = segments.iter().any(|&(a, b)| t >= a && t < b);
            let line = !(host_low || dev_low);
            let was = armed;
            armed |= !host_low;
            if !was {
                idle_from = t;
            }
            if was {
                let fall = prev && !line;
                let rise = !prev && line;
                match st {
                    St::Idle => {
                        if fall {
                            if t - idle_from < u(400) {
                                fail(format!("line high for only {} before the attention at {}", us((t - idle_from) as usize), us(t as usize)));
                            }
                            st = St::Attention;
                            fell = t;
                        }
                    }
                    St::Attention => {
                        if rise {
                            let low = t - fell;
                            if !(u(780)..=u(820)).contains(&low) {
                                fail(format!("attention low for {}", us(low as usize)));
                            }
                            rose = t;
                            st = St::Sync;
                        }
                    }
                    St::Sync => {
                        if fall {
                            let high = t - rose;
                            if !(u(60)..=u(70)).contains(&high) {
                                fail(format!("sync high for {}", us(high as usize)));
                            }
                            st = St::Bits;
                            bits.clear();
                            want_bits = 9;
                            fell = t;
                        }
                    }
                    St::Bits => {
                        if rise {
                            let low = t - fell;
                            let b = if low.abs_diff(u(35)) <= u(3) {
                                true
                            } else if low.abs_diff(u(65)) <= u(3) {
                                false
                            } else {
                                fail(format!("a bit cell low for {} at {}", us(low as usize), us(fell as usize)));
                                false
                            };
                            bits.push(b);
                            rose = t;
                            if bits.len() == want_bits {
                                // The stop bit's low part is over.
                                if *bits.last().unwrap() {
                                    fail("the stop bit is a 1".into());
                                }
                                stop_end = t;
                                if want_bits == 9 {
                                    command = bits[..8].iter().fold(0, |v, &b| v << 1 | u8::from(b));
                                    let (addr, cmd, reg) = (command >> 4, command >> 2 & 3, command & 3);
                                    listen = cmd == 0b10;
                                    if cmd == 0b11 {
                                        // Talk.
                                        if let Some(&v) = regs.get(&(addr, reg)) {
                                            let mut at = t + u(delays[n % delays.len()]);
                                            segments.clear();
                                            let mut cellbits = vec![true];
                                            cellbits.extend((0..16).rev().map(|k| v >> k & 1 == 1));
                                            cellbits.push(false);
                                            for b in cellbits {
                                                let low = if b { 35 } else { 65 };
                                                segments.push((at, at + u(low)));
                                                at += u(100);
                                            }
                                            busy_until = segments.last().unwrap().1;
                                            st = St::Answer;
                                        } else {
                                            st = St::Idle;
                                            idle_from = t;
                                        }
                                        n += 1;
                                    } else if listen {
                                        bits.clear();
                                        want_bits = 18;
                                        n += 1;
                                    } else {
                                        fail(format!("command {command:02x} is neither Talk nor Listen"));
                                    }
                                } else {
                                    // Listen data: start 1, 16 bits, stop.
                                    if !bits[0] {
                                        fail("the Listen start bit is a 0".into());
                                    }
                                    let v = bits[1..17].iter().fold(0u16, |v, &b| v << 1 | u16::from(b));
                                    regs.insert((command >> 4, command & 3), v);
                                    st = St::Idle;
                                    idle_from = t;
                                }
                            }
                        }
                        if fall {
                            if !bits.is_empty() || want_bits == 18 {
                                if want_bits == 18 && bits.is_empty() {
                                    let gap = t - stop_end;
                                    if !(u(160)..=u(240)).contains(&gap) {
                                        fail(format!("Listen data {} after the stop bit", us(gap as usize)));
                                    }
                                } else {
                                    let cell = t - fell;
                                    if !(u(97)..=u(103)).contains(&cell) {
                                        fail(format!("a bit cell of {} at {}", us(cell as usize), us(fell as usize)));
                                    }
                                }
                            }
                            fell = t;
                        }
                    }
                    St::Answer => {
                        if host_low {
                            fail(format!("the host pulls the line at {} while a device answers", us(t as usize)));
                        }
                        if t >= busy_until {
                            segments.clear();
                            st = St::Idle;
                            idle_from = t;
                        }
                    }
                }
                if rise && st == St::Idle {
                    idle_from = t;
                }
            }
            prev = line;
            chip.uio_in = (chip.uio_in & !1) | u8::from(line);
        }));
        start(h, entry);
        h.ticks(500 * US);
        let mut got = Vec::new();
        for &(c, d, _) in STEPS.iter() {
            let words = match d {
                Some(v) => (host.listen)(c, v),
                None => (host.talk)(c),
            };
            let rx = serve(h, &words, 4500 * US);
            if d.is_none() {
                got.push((host.answer)(&rx));
            }
        }
        if let Some(m) = fault.borrow().clone() {
            return Err(m);
        }
        let want: Vec<Option<u16>> = STEPS.iter().filter(|s| s.1.is_none()).map(|s| s.2).collect();
        check(got == want, || format!("answers {got:04x?}, expected {want:04x?}"))
    })
}
