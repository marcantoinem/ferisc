//! Centronics host: a printer model on D0-D7 (GPIO 0-7), nStrobe (output
//! GPIO 8), Busy (input GPIO 8) and nAck (input GPIO 9).

use super::*;

const BYTES: [u8; 8] = [b'H', b'i', 0x0D, 0x0A, 0x00, 0xFF, 0x55, 0xAA];

pub fn judge(entry: &Entry) -> Verdict {
    run(|h| {
        let got = Rc::new(RefCell::new(Vec::new()));
        let fault: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let (log, err) = (got.clone(), fault.clone());
        // Busy time of each byte, in clocks: some fast, some slow.
        let busy_for = [3 * US, 40 * US, 1 * US, 200 * US, 2 * US, 10 * US, 1000 * US, 5 * US];
        let mut strobe_prev = true;
        let mut armed = false; // nStrobe has been high once
        let mut data_since = 0u64; // when D last changed
        let mut data_prev = 0u8;
        let mut fell_at = 0u64;
        let mut rose_at: Option<u64> = None;
        let mut latched = 0u8;
        let mut busy_until: Option<u64> = None;
        let mut ack: Option<(u64, u64)> = None; // nAck low from..to
        let mut acked = true;
        let mut n = 0usize;
        h.external = Some(Box::new(move |chip, t| {
            let mut fail = |m: String| {
                if err.borrow().is_none() {
                    *err.borrow_mut() = Some(m);
                }
            };
            let d = if chip.uio_oe == 0xFF { chip.uio_out } else { 0 };
            let strobe = out_pin(chip, 0);
            armed |= strobe;
            if !armed {
                return;
            }
            if d != data_prev {
                if !strobe {
                    fail(format!("D changed while nStrobe was low at {}", us(t as usize)));
                }
                if let Some(r) = rose_at {
                    if t - r < US as u64 {
                        fail(format!("D changed {} after nStrobe rose", us((t - r) as usize)));
                    }
                }
                data_prev = d;
                data_since = t;
            }
            let busy = busy_until.is_some_and(|b| t < b);
            let nack_low = ack.is_some_and(|(a, b)| t >= a && t < b);
            if strobe_prev && !strobe {
                if chip.uio_oe != 0xFF {
                    fail("D0-D7 are not outputs".into());
                }
                if busy || nack_low || !acked {
                    fail(format!("nStrobe fell at {} before the previous byte was acknowledged", us(t as usize)));
                }
                if t - data_since < US as u64 {
                    fail(format!("D set up only {} before nStrobe", us((t - data_since) as usize)));
                }
                fell_at = t;
                latched = d;
                rose_at = None;
                acked = false;
                let b = t + 30 + busy_for[n % busy_for.len()] as u64;
                busy_until = Some(b);
                ack = Some((b - 150, b + 150));
                n += 1;
            }
            if !strobe_prev && strobe {
                let low = t - fell_at;
                if !(US as u64..=5 * US as u64).contains(&low) {
                    fail(format!("nStrobe low for {}", us(low as usize)));
                }
                rose_at = Some(t);
                log.borrow_mut().push(latched);
            }
            if ack.is_some_and(|(_, b)| t >= b) && !acked {
                acked = true;
            }
            strobe_prev = strobe;
            // Busy rises 18 clocks (300 ns) after nStrobe falls.
            let busy_pin = busy_until.is_some_and(|b| t >= fell_at + 18 && t < b);
            drive(chip, 0, busy_pin);
            drive(chip, 1, !nack_low);
        }));
        drive(&mut h.chip, 1, true);
        start(h, entry);
        h.ticks(20 * US);
        let words: Vec<u32> = BYTES.iter().map(|&b| u32::from(b)).collect();
        serve(h, &words, 2000 * US);
        if let Some(m) = fault.borrow().clone() {
            return Err(m);
        }
        check(got.borrow()[..] == BYTES, || format!("printed {:02x?}, expected {BYTES:02x?}", got.borrow()))
    })
}
