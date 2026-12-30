//! ADNS-5020 host: a sensor model on SCLK (output GPIO 8), NCS (output GPIO
//! 9) and SDIO (GPIO 0, open drain), then sigrok's spi + adns5020 decoders.

use super::*;

/// (host word, RX byte if a read).
const STEPS: [(u32, Option<u32>); 6] = [
    (0x00 << 8, Some(0x12)),
    (0x8000 | 0x0D << 8 | 0xA5, None),
    (0x0D << 8, Some(0xA5)),
    (0x03 << 8, Some(0x07)),
    (0x3F << 8, Some(0xED)),
    (0x8000 | 0x0D << 8 | 0x01, None),
];

pub fn judge(entry: &Entry) -> Verdict {
    run(|h| {
        let fault: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let err = fault.clone();
        let mut regs = [0u8; 128];
        regs[0x00] = 0x12;
        regs[0x03] = 0x07;
        regs[0x3F] = 0xED;
        let (mut sclk_prev, mut host_prev) = (true, false);
        let mut since = 0u64;
        let mut armed = false;
        let mut nbits = 0u32;
        let mut shift = 0u32;
        let mut addr_rise = 0u64; // the 8th rising edge of the address
        let mut reading: Option<u8> = None;
        let mut busy_until = 0u64; // the next command may start after
        let mut sensor_low = false;
        // A change of SDIO seen with SCLK high: an error unless SCLK falls
        // within 2 clocks (the two pins may switch a clock apart).
        let mut pending: Option<(u64, String)> = None;
        h.external = Some(Box::new(move |chip, t| {
            let mut fail = |m: String| {
                if err.borrow().is_none() {
                    *err.borrow_mut() = Some(m);
                }
            };
            let sclk = out_pin(chip, 0);
            let ncs = out_pin(chip, 1);
            let host_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            let was_armed = armed;
            armed |= sclk;
            if std::env::var_os("R3_DEBUG").is_some() && (sclk != sclk_prev || host_low != host_prev) && t > 30 * US as u64 && t < 70 * US as u64 {
                println!("{} sclk {} host_low {} nbits {nbits} reading {reading:?}", us(t as usize), sclk, host_low);
            }
            if was_armed {
                if sclk != sclk_prev {
                    if t - since < 30 {
                        fail(format!("SCLK half of {} at {}", us((t - since) as usize), us(t as usize)));
                    }
                    since = t;
                    if ncs {
                        fail("SCLK moves while NCS is high".into());
                    }
                }
                let rise = sclk && !sclk_prev;
                let fall = !sclk && sclk_prev;
                if host_low != host_prev && sclk {
                    let release_after_address = !host_low && (nbits == 8 && reading.is_some() || nbits == 0);
                    if !release_after_address {
                        pending = Some((t, format!("the host changed SDIO with SCLK high at {} (bit {nbits}, {})", us(t as usize), if host_low { "drives" } else { "releases" })));
                    }
                }
                if fall {
                    pending = None;
                }
                if let Some((p, m)) = pending.clone() {
                    if t > p + 2 {
                        fail(m);
                    }
                }
                if fall && nbits == 0 && t < busy_until {
                    fail(format!("a command at {}, {} too early after the last one", us(t as usize), us((busy_until - t) as usize)));
                }
                let level = !(host_low || sensor_low);
                if let Some(a) = reading {
                    if host_low && (nbits > 8 || fall) {
                        fail(format!("the host drives SDIO at {} while the sensor answers", us(t as usize)));
                    }
                    if fall && nbits == 8 && t - addr_rise < 4 * US as u64 {
                        fail(format!("data clocked {} after the address", us((t - addr_rise) as usize)));
                    }
                    if fall && nbits >= 8 {
                        sensor_low = regs[a as usize] >> (15 - nbits) & 1 == 0;
                    }
                    if rise && nbits >= 8 {
                        nbits += 1;
                        if nbits == 16 {
                            reading = None;
                            nbits = 0;
                            busy_until = t + US as u64;
                        }
                    }
                } else if rise {
                    shift = shift << 1 | u32::from(level);
                    nbits += 1;
                    if nbits == 8 && shift & 0x80 == 0 {
                        reading = Some(shift as u8 & 0x7F);
                        addr_rise = t;
                    } else if nbits == 16 {
                        regs[(shift >> 8 & 0x7F) as usize] = shift as u8;
                        nbits = 0;
                        shift = 0;
                        busy_until = t + 30 * US as u64;
                    }
                }
                if reading.is_none() {
                    sensor_low = false;
                }
                if nbits == 0 && reading.is_none() {
                    shift = 0;
                }
            }
            sclk_prev = sclk;
            host_prev = host_low;
            let level = !(host_low || sensor_low);
            chip.uio_in = (chip.uio_in & !1) | u8::from(level);
        }));
        start(h, entry);
        let lines = capture(h, vec![output(0), output(1), Box::new(|chip: &Chip<'_>| chip.uio_in & 1 == 1)]);
        h.ticks(10 * US);
        let words: Vec<u32> = STEPS.iter().map(|s| s.0).collect();
        let rx = serve(h, &words, 600 * US);
        if let Some(m) = fault.borrow().clone() {
            return Err(m);
        }
        let want: Vec<u32> = STEPS.iter().filter_map(|s| s.1).collect();
        check(rx == want, || format!("RX {rx:02x?}, expected {want:02x?}"))?;
        let all = lines.borrow();
        let first = all.iter().position(|&w| w & 1 == 1).unwrap_or(0);
        let text = sigrok("adns5020", &all[first..], 60_000_000, "spi:clk=0:cs=1:mosi=2:cpol=1:cpha=1,adns5020", "adns5020");
        let want = ["Product_ID: 18", "Mouse_Control: 0xa5", "Mouse_Control: 165", "Delta_X: 7", "Inv_Rev_ID: 237", "Mouse_Control: 0x1"];
        check(text == want, || format!("sigrok adns5020 read {text:?}, expected {want:?}"))
    })
}
