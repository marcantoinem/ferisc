//! IEEE-488 talker: a listener model doing the three-wire handshake, then
//! sigrok's ieee488 decoder on DIO1-8, EOI, DAV, NRFD, NDAC (ATN high).

use super::*;

const WORDS: [u32; 7] = [b'*' as u32, b'I' as u32, b'D' as u32, b'N' as u32, b'?' as u32, 0x0A | 0x100, 0x00];

pub fn judge(entry: &Entry) -> Verdict {
    run(|h| {
        let got = Rc::new(RefCell::new(Vec::new()));
        let fault: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let (log, err) = (got.clone(), fault.clone());
        // Listener delays per byte, in clocks: (NRFD low after DAV, NDAC
        // high after DAV, NDAC low after DAV high, NRFD high after that).
        let delays = [(0, 1, 0, 1), (30, 120, 30, 3000), (2, 2, 2, 2), (600, 60_000, 10, 0), (60, 300, 600, 600), (1, 1, 1, 1), (100, 100, 100, 100)];
        let mut n = 0usize;
        let (mut nrfd, mut ndac) = (true, false); // line levels, high = not asserted
        let mut dav_prev = true;
        let mut bus_prev = (0u8, true);
        let mut bus_since = 0u64;
        let mut dav_fell = 0u64;
        let mut dav_rose = 0u64;
        let mut latched = (0u8, false);
        let mut armed = false;
        h.external = Some(Box::new(move |chip, t| {
            let mut fail = |m: String| {
                if err.borrow().is_none() {
                    *err.borrow_mut() = Some(m);
                }
            };
            let dav = out_pin(chip, 0);
            armed |= dav;
            if !armed {
                return;
            }
            let dio = if chip.uio_oe == 0xFF { !chip.uio_out } else { 0xFF };
            let eoi = out_pin(chip, 1);
            if (dio, eoi) != bus_prev {
                if !dav {
                    fail(format!("DIO or EOI changed while DAV was low at {}", us(t as usize)));
                }
                bus_prev = (dio, eoi);
                bus_since = t;
            }
            let d = delays[n % delays.len()];
            if dav_prev && !dav {
                if !nrfd || ndac {
                    fail(format!("DAV fell at {} while NRFD was low or NDAC high", us(t as usize)));
                }
                if chip.uio_oe != 0xFF {
                    fail("DIO1-8 are not outputs".into());
                }
                if t - bus_since < 2 * US as u64 {
                    fail(format!("DAV fell {} after DIO/EOI were set", us((t - bus_since) as usize)));
                }
                dav_fell = t;
                latched = (dio, !eoi);
            }
            if !dav_prev && dav {
                dav_rose = t;
                if ndac {
                    log.borrow_mut().push(latched);
                    n += 1;
                } else {
                    fail(format!("DAV rose at {} before NDAC went high", us(t as usize)));
                }
            }
            dav_prev = dav;
            if !dav {
                if t >= dav_fell + d.0 {
                    nrfd = false;
                }
                if t >= dav_fell + d.1 && !nrfd {
                    ndac = true;
                }
            } else if ndac && t >= dav_rose + d.2 && dav_rose > dav_fell {
                ndac = false;
            } else if !ndac && !nrfd && t >= dav_rose + d.2 + d.3 && dav_rose > dav_fell {
                nrfd = true;
            }
            drive(chip, 0, nrfd);
            drive(chip, 1, ndac);
        }));
        drive(&mut h.chip, 0, true);
        drive(&mut h.chip, 1, false);
        start(h, entry);
        let mut probes: Vec<Probe> = (0..8).map(|i| -> Probe { Box::new(move |chip: &Chip<'_>| chip.uio_oe >> i & 1 == 0 || chip.uio_out >> i & 1 == 1) }).collect();
        probes.extend([output(1), output(0), input(0), input(1), Box::new(|_: &Chip<'_>| true) as Probe]);
        let lines = capture(h, probes);
        h.ticks(20 * US);
        serve(h, &WORDS, 2000 * US);
        if let Some(m) = fault.borrow().clone() {
            return Err(m);
        }
        let want: Vec<(u8, bool)> = WORDS.iter().map(|&w| (w as u8, w & 0x100 != 0)).collect();
        check(got.borrow()[..] == want[..], || format!("accepted {:02x?}, expected {want:02x?}", got.borrow()))?;
        let all = lines.borrow();
        // From the moment DAV is first high (outputs are low out of reset).
        let first = all.iter().position(|&w| w >> 9 & 1 == 1).unwrap_or(0);
        let text = sigrok(
            "ieee488",
            &all[first..],
            60_000_000,
            "ieee488:dio1=0:dio2=1:dio3=2:dio4=3:dio5=4:dio6=5:dio7=6:dio8=7:eoi=8:dav=9:nrfd=10:ndac=11:atn=12",
            "ieee488=gpib:eois",
        );
        let want = ["*", "I", "D", "N", "?", "[LF]", "EOI", "[NUL]"];
        check(text == want, || format!("sigrok ieee488 read {text:?}, expected {want:?}"))
    })
}
