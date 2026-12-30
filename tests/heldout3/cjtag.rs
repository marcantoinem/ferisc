//! cJTAG probe: a target model (escape, activation, OScan1, a TAP with
//! IDCODE and BYPASS) on TCKC (output GPIO 8) and TMSC (GPIO 0, open drain),
//! then sigrok's cjtag decoder.

use super::*;

pub struct Host {
    pub activate: fn() -> Vec<u32>,
    pub scan: fn(&[(bool, bool)]) -> Vec<u32>,
    pub tdo: fn(&[u32], usize) -> Vec<bool>,
}

const IDCODE: u32 = 0x4BA0_0477;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tap {
    Reset,
    Idle,
    SelDr,
    CapDr,
    ShDr,
    Ex1Dr,
    PauseDr,
    Ex2Dr,
    UpdDr,
    SelIr,
    CapIr,
    ShIr,
    Ex1Ir,
    PauseIr,
    Ex2Ir,
    UpdIr,
}

fn next(s: Tap, tms: bool) -> Tap {
    use Tap::*;
    match (s, tms) {
        (Reset, true) => Reset,
        (Reset, false) => Idle,
        (Idle, true) => SelDr,
        (Idle, false) => Idle,
        (SelDr, true) => SelIr,
        (SelDr, false) => CapDr,
        (CapDr, true) | (ShDr, true) => Ex1Dr,
        (CapDr, false) | (ShDr, false) => ShDr,
        (Ex1Dr, true) => UpdDr,
        (Ex1Dr, false) => PauseDr,
        (PauseDr, true) => Ex2Dr,
        (PauseDr, false) => PauseDr,
        (Ex2Dr, true) => UpdDr,
        (Ex2Dr, false) => ShDr,
        (UpdDr, true) | (UpdIr, true) => SelDr,
        (UpdDr, false) | (UpdIr, false) => Idle,
        (SelIr, true) => Reset,
        (SelIr, false) => CapIr,
        (CapIr, true) | (ShIr, true) => Ex1Ir,
        (CapIr, false) | (ShIr, false) => ShIr,
        (Ex1Ir, true) => UpdIr,
        (Ex1Ir, false) => PauseIr,
        (PauseIr, true) => Ex2Ir,
        (PauseIr, false) => PauseIr,
        (Ex2Ir, true) => UpdIr,
        (Ex2Ir, false) => ShIr,
    }
}

/// The JTAG cycles of the scans: (TMS, TDI).
fn scans() -> Vec<Vec<(bool, bool)>> {
    let tms = |v: &[u8]| v.iter().map(|&b| (b == 1, false)).collect::<Vec<_>>();
    let shift = |bits: u64, n: usize| (0..n).map(|i| (i == n - 1, bits >> i & 1 == 1)).collect::<Vec<_>>();
    let mut a = tms(&[1, 1, 1, 1, 1, 0, 1, 1, 0, 0]);
    a.extend(shift(0xE, 4));
    a.extend(tms(&[1, 0]));
    let mut b = tms(&[1, 0, 0]);
    b.extend(shift(0, 32));
    b.extend(tms(&[1, 0]));
    let mut c = tms(&[1, 1, 0, 0]);
    c.extend(shift(0xF, 4));
    c.extend(tms(&[1, 1, 0, 0]));
    c.extend(shift(0b1011_0010, 8));
    c.extend(tms(&[1, 0]));
    vec![a, b, c]
}

pub fn judge(entry: &Entry, host: Host) -> Verdict {
    run(|h| {
        let fault: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let tdo_log: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));
        let (err, log) = (fault.clone(), tdo_log.clone());
        let (mut tck_prev, mut host_prev) = (false, false);
        let mut tck_since = 0u64;
        let mut edges_high = 0u32; // TMSC edges while TCKC high
        let mut line_prev = true;
        let mut last_edge = 0u64;
        let mut oac: Option<usize> = None; // activation bits seen
        let mut act_bits: Vec<bool> = Vec::new();
        let mut oscan = false;
        let mut phase = 0u8; // 0 nTDI, 1 TMS, 2 TDO
        let (mut tdi, mut tms) = (false, false);
        let mut tap = Tap::Reset;
        let mut ir = 0xEu8;
        let mut ir_sh = 0u8;
        let mut dr_sh = 0u64;
        let mut target_low = false;
        let mut tdo_slot = false;
        let mut armed = false;
        h.external = Some(Box::new(move |chip, t| {
            let mut fail = |m: String| {
                if err.borrow().is_none() {
                    *err.borrow_mut() = Some(m);
                }
            };
            let tck = out_pin(chip, 0);
            let host_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            let was = armed;
            armed |= !tck && chip.uio_oe & 1 == 0;
            let line = !(host_low || target_low);
            if was {
                if tck != tck_prev {
                    if t - tck_since < 30 {
                        fail(format!("TCKC half of {} at {}", us((t - tck_since) as usize), us(t as usize)));
                    }
                    tck_since = t;
                }
                let rise = tck && !tck_prev;
                let fall = !tck && tck_prev;
                if line != line_prev && tck && !rise {
                    if t - last_edge < 12 && edges_high > 0 {
                        fail(format!("TMSC edges {} apart during the escape", us((t - last_edge) as usize)));
                    }
                    edges_high += 1;
                    last_edge = t;
                }
                if fall {
                    if edges_high > 0 {
                        if edges_high == 6 {
                            oac = Some(0);
                            act_bits.clear();
                            oscan = false;
                        } else if !(oscan && phase == 0 && edges_high <= 1) {
                            fail(format!("{edges_high} TMSC edges while TCKC was high, at {}", us(t as usize)));
                        }
                    }
                    edges_high = 0;
                    // The target drives TDO for the TCKC cycle that starts here.
                    target_low = false;
                    tdo_slot = oscan && phase == 2;
                    if tdo_slot {
                        let bit = match tap {
                            Tap::ShDr => dr_sh & 1 == 1,
                            Tap::ShIr => ir_sh & 1 == 1,
                            _ => true,
                        };
                        target_low = !bit;
                    }
                }
                if host_low && tdo_slot && !tck_since_is_fresh(t, tck_since, fall) {
                    fail(format!("the probe drives TMSC at {} during a TDO bit", us(t as usize)));
                }
                if rise {
                    if let Some(k) = oac {
                        act_bits.push(line);
                        if k + 1 == 12 {
                            let want = [false, false, true, true, false, false, false, true, false, false, false, false];
                            if act_bits != want {
                                fail(format!("activation bits {:?}", act_bits.iter().map(|&b| u8::from(b)).collect::<Vec<_>>()));
                            }
                            oac = None;
                            oscan = true;
                            phase = 0;
                            tap = Tap::Reset;
                        } else {
                            oac = Some(k + 1);
                        }
                    } else if oscan {
                        match phase {
                            0 => {
                                tdi = !line;
                                phase = 1;
                            }
                            1 => {
                                tms = line;
                                phase = 2;
                            }
                            _ => {
                                log.borrow_mut().push(line);
                                match tap {
                                    Tap::CapDr => dr_sh = if ir == 0xE { u64::from(IDCODE) } else { 0 },
                                    Tap::CapIr => ir_sh = 0b0001,
                                    Tap::ShDr => {
                                        let len = if ir == 0xE { 32 } else { 1 };
                                        dr_sh = dr_sh >> 1 | u64::from(tdi) << (len - 1);
                                    }
                                    Tap::ShIr => ir_sh = ir_sh >> 1 | u8::from(tdi) << 3,
                                    Tap::UpdIr => {}
                                    _ => {}
                                }
                                let n = next(tap, tms);
                                if n == Tap::UpdIr {
                                    ir = ir_sh & 15;
                                }
                                if n == Tap::Reset {
                                    ir = 0xE;
                                }
                                // Capture happens on entering Capture.
                                if n == Tap::CapDr {
                                    dr_sh = if ir == 0xE { u64::from(IDCODE) } else { 0 };
                                }
                                if n == Tap::CapIr {
                                    ir_sh = 0b0001;
                                }
                                tap = n;
                                phase = 0;
                            }
                        }
                    } else if host_low != host_prev {
                        // Before activation nothing matters but escapes.
                    }
                }
                if host_low != host_prev && tck && !rise && !(oac.is_none() && !oscan) && edges_high == 0 {
                    fail(format!("TMSC changed with TCKC high at {}", us(t as usize)));
                }
            }
            tck_prev = tck;
            host_prev = host_low;
            line_prev = !(host_low || target_low);
            chip.uio_in = (chip.uio_in & !1) | u8::from(line_prev);
        }));
        // Corrected after the first run: the recording starts before the
        // program is loaded, so that sigrok sees TCKC rise before the escape
        // even when init() already takes TCKC high.
        let lines = capture(h, vec![output(0), Box::new(|chip: &Chip<'_>| chip.uio_in & 1 == 1)]);
        start(h, entry);
        h.ticks(5 * US);
        serve(h, &(host.activate)(), 50 * US);
        let mut got = Vec::new();
        for s in scans() {
            let start = tdo_log.borrow().len();
            let rx = serve(h, &(host.scan)(&s), 3 * s.len() * 2 * US + 50 * US);
            got.push(((host.tdo)(&rx, s.len()), tdo_log.borrow()[start..].to_vec()));
        }
        if let Some(m) = fault.borrow().clone() {
            return Err(m);
        }
        for (k, (mine, model)) in got.iter().enumerate() {
            check(mine.len() == scans()[k].len() && model.len() == mine.len(), || format!("scan {k}: {} TDO bits from tdo(), {} seen by the target", mine.len(), model.len()))?;
            check(mine == model, || format!("scan {k}: tdo() gives {mine:?}, the line had {model:?}"))?;
        }
        // The IDCODE in scan 1, the bypassed bits in scan 2.
        let id: u32 = got[1].0[3..35].iter().rev().fold(0, |v, &b| v << 1 | u32::from(b));
        check(id == IDCODE, || format!("IDCODE read {id:08x}"))?;
        let text = sigrok("cjtag", &lines.borrow(), 60_000_000, "cjtag:tckc=0:tmsc=1", "cjtag=bitstrings-tdi:bitstrings-tdo");
        let want = [
            "IR TDI: 1110 (0xe), 4 bits",
            "IR TDO: 0001 (0x1), 4 bits",
            "DR TDI: 00000000000000000000000000000000 (0x0), 32 bits",
            "DR TDO: 01001011101000000000010001110111 (0x4ba00477), 32 bits",
            "IR TDI: 1111 (0xf), 4 bits",
            "IR TDO: 0001 (0x1), 4 bits",
            "DR TDI: 10110010 (0xb2), 8 bits",
            "DR TDO: 01100100 (0x64), 8 bits",
        ];
        check(text == want, || format!("sigrok cjtag read {text:?}, expected {want:?}"))
    })
}

fn tck_since_is_fresh(t: u64, since: u64, fall: bool) -> bool {
    fall || t - since <= 2
}
