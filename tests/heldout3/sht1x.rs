//! SHT1x host: a sensor model on SCK (output GPIO 8) and DATA (GPIO 0, open
//! drain).

use super::*;

/// (command, measuring time in clocks, MSB, LSB, CRC).
const MEASURE: [(u8, usize, u8, u8, u8); 3] = [(0x03, 1500 * US, 0x17, 0x4C, 0x86), (0x05, 4000 * US, 0x05, 0x9C, 0x31), (0x03, 1000 * US, 0x1A, 0xFF, 0x00)];

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Idle,
    /// Transmission start: the step reached (1: DATA fell with SCK high, 2:
    /// SCK low, 3: SCK high, 4: DATA rose with SCK high).
    Start(u8),
    Command,
    Measuring,
    Reading,
}

pub fn judge(entry: &Entry) -> Verdict {
    run(|h| {
        let fault: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let err = fault.clone();
        let mut st = State::Idle;
        let (mut sck_prev, mut host_prev) = (false, false);
        let mut sck_since = 0u64;
        let mut bits = 0u32;
        let mut nbits = 0u32;
        let mut cmd_n = 0usize;
        let mut sensor_low = false;
        let mut ready_at = 0u64;
        let mut out: Vec<bool> = Vec::new(); // bits the sensor sends, 27 = 3 x (8 + ack slot)
        let mut clock = 0usize; // falling edges since ready
        let mut armed = false;
        h.external = Some(Box::new(move |chip, t| {
            let mut fail = |m: String| {
                if err.borrow().is_none() {
                    *err.borrow_mut() = Some(m);
                }
            };
            let sck = out_pin(chip, 0);
            let host_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            let level = !(host_low || sensor_low);
            armed |= chip.uio_oe & 1 == 0;
            if !armed {
                chip.uio_in = (chip.uio_in & !1) | 1;
                return;
            }
            if sck != sck_prev {
                if t - sck_since < US as u64 && t > 0 {
                    fail(format!("SCK half of {} at {}", us((t - sck_since) as usize), us(t as usize)));
                }
                sck_since = t;
            }
            let rise = sck && !sck_prev;
            let fall = !sck && sck_prev;
            if host_low != host_prev && sck && !matches!(st, State::Idle | State::Start(_)) {
                fail(format!("DATA changed by the host while SCK was high at {}", us(t as usize)));
            }
            match st {
                State::Idle => {
                    if host_low && !host_prev && sck {
                        st = State::Start(1);
                    } else if host_low != host_prev && sck {
                        fail(format!("DATA changed with SCK high at {} outside a transmission start", us(t as usize)));
                    }
                }
                State::Start(k) => {
                    let next = match k {
                        1 if fall => Some(2),
                        2 if rise => Some(3),
                        3 if !host_low && host_prev && sck => Some(4),
                        4 if fall => {
                            st = State::Command;
                            bits = 0;
                            nbits = 0;
                            None
                        }
                        _ if host_low != host_prev || rise || fall => {
                            fail(format!("not a transmission start at {} (step {k})", us(t as usize)));
                            None
                        }
                        _ => None,
                    };
                    if let Some(n) = next {
                        st = State::Start(n);
                    }
                }
                State::Command => {
                    if rise && nbits < 8 {
                        bits = bits << 1 | u32::from(level);
                        nbits += 1;
                    }
                    if fall && nbits == 8 {
                        // ACK on the 9th clock.
                        sensor_low = true;
                        nbits = 9;
                        if host_low {
                            fail("the host still pulls DATA after the 8th bit".into());
                        }
                    } else if fall && nbits == 9 {
                        sensor_low = false;
                        let m = MEASURE[cmd_n % MEASURE.len()];
                        if bits as u8 != m.0 {
                            fail(format!("command {bits:02x}, expected {:02x}", m.0));
                        }
                        ready_at = t + m.1 as u64;
                        st = State::Measuring;
                    }
                }
                State::Measuring => {
                    if rise || fall {
                        fail(format!("SCK moved at {} during the measurement", us(t as usize)));
                    }
                    if t >= ready_at {
                        let m = MEASURE[cmd_n % MEASURE.len()];
                        out.clear();
                        for b in [m.2, m.3, m.4] {
                            out.extend((0..8).rev().map(|k| b >> k & 1 == 1));
                            out.push(true); // ACK slot: released
                        }
                        // DATA low: done; also MSB bit 7 (0 here).
                        sensor_low = true;
                        clock = 0;
                        st = State::Reading;
                    }
                }
                State::Reading => {
                    if rise && clock % 9 == 8 {
                        let want_ack = clock / 9 < 2;
                        if host_low != want_ack {
                            fail(format!("byte {}: {}", clock / 9, if want_ack { "no ACK" } else { "ACK after the CRC" }));
                        }
                    }
                    if fall {
                        clock += 1;
                        if clock == 27 {
                            sensor_low = false;
                            cmd_n += 1;
                            st = State::Idle;
                        } else {
                            sensor_low = !out[clock];
                        }
                    }
                }
            }
            sck_prev = sck;
            host_prev = host_low;
            let level = !(host_low || sensor_low);
            chip.uio_in = (chip.uio_in & !1) | u8::from(level);
        }));
        start(h, entry);
        h.ticks(20 * US);
        let words: Vec<u32> = MEASURE.iter().map(|m| u32::from(m.0)).collect();
        let rx = serve(h, &words, 8000 * US);
        if let Some(m) = fault.borrow().clone() {
            return Err(m);
        }
        check(!out_pin(&h.chip, 0), || "SCK is not low at the end".into())?;
        let want: Vec<u32> = MEASURE.iter().map(|m| u32::from(m.2) << 16 | u32::from(m.3) << 8 | u32::from(m.4)).collect();
        check(rx == want, || format!("RX {rx:06x?}, expected {want:06x?}"))
    })
}
