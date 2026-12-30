//! SLE 4442 reader: a card model on RST (output GPIO 8), CLK (output GPIO 9)
//! and I/O (GPIO 0, open drain), then sigrok's sle44xx decoder.

use super::*;

const ATR: [u8; 4] = [0xA2, 0x13, 0x10, 0x91];
const PROTECTION: [u8; 4] = [0x0F, 0xF0, 0x33, 0xCC];

fn main_memory() -> Vec<u8> {
    (0..=255u8).map(|i| i.wrapping_mul(37) ^ 0x5A).collect()
}

pub struct Host {
    pub atr: fn() -> Vec<u32>,
    pub read_main: fn(u8) -> Vec<u32>,
    pub read_protection: fn() -> Vec<u32>,
    pub bytes: fn(&[u32]) -> Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Idle,
    ResetClocked,
    Command,
    /// Waiting for the first falling CLK edge after the stop.
    Stopped,
    Out,
}

pub fn judge(entry: &Entry, host: Host) -> Verdict {
    run(|h| {
        let fault: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let err = fault.clone();
        let mem = main_memory();
        let mut st = State::Idle;
        let (mut rst_prev, mut clk_prev, mut host_prev) = (false, false, false);
        let mut clk_since = 0u64;
        let mut armed = false;
        let mut cmd = 0u32;
        let mut nbits = 0u32;
        let mut out: Vec<bool> = Vec::new();
        let mut k = 0usize; // next bit of `out` to put on I/O
        let mut card_low = false;
        let mut extra = false; // one more CLK pulse after a command's data
        h.external = Some(Box::new(move |chip, t| {
            let mut fail = |m: String| {
                if err.borrow().is_none() {
                    *err.borrow_mut() = Some(m);
                }
            };
            let rst = out_pin(chip, 0);
            let clk = out_pin(chip, 1);
            let host_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            let was = armed;
            armed |= chip.uio_oe & 1 == 0 && !clk && !rst;
            if was {
                if clk != clk_prev {
                    if t - clk_since < 10 * US as u64 {
                        fail(format!("CLK half of {} at {}", us((t - clk_since) as usize), us(t as usize)));
                    }
                    clk_since = t;
                }
                let rise = clk && !clk_prev;
                let fall = !clk && clk_prev;
                if host_low && matches!(st, State::Out | State::Stopped) && !(st == State::Stopped && !fall) {
                    fail(format!("the host drives I/O at {} while the card answers", us(t as usize)));
                }
                if rst && !rst_prev {
                    st = State::Idle;
                    card_low = false;
                }
                match st {
                    State::Idle => {
                        if rst && rise {
                            st = State::ResetClocked;
                        } else if host_low && !host_prev {
                            if clk {
                                st = State::Command;
                                cmd = 0;
                                nbits = 0;
                            } else {
                                fail(format!("I/O pulled low at {} outside a command", us(t as usize)));
                            }
                        }
                    }
                    State::ResetClocked => {
                        if !rst && rst_prev {
                            out = ATR.iter().flat_map(|&b| (0..8).map(move |i| b >> i & 1 == 1)).collect();
                            k = 0;
                            card_low = !out[0];
                            k = 1;
                            extra = false;
                            st = State::Out;
                        }
                    }
                    State::Command => {
                        if host_low != host_prev && clk {
                            if !host_low && (nbits == 24 || nbits == 25) {
                                // Stop.
                                let (ctrl, addr) = (cmd as u8, (cmd >> 8) as u8);
                                out = match ctrl {
                                    0x30 => mem[addr as usize..].iter().flat_map(|&b| (0..8).map(move |i| b >> i & 1 == 1)).collect(),
                                    0x34 => PROTECTION.iter().flat_map(|&b| (0..8).map(move |i| b >> i & 1 == 1)).collect(),
                                    _ => {
                                        fail(format!("unknown command {cmd:06x}"));
                                        Vec::new()
                                    }
                                };
                                k = 0;
                                extra = true;
                                st = State::Stopped;
                            } else {
                                fail(format!("I/O changed with CLK high at {} (bit {nbits})", us(t as usize)));
                            }
                        }
                        if rise {
                            if nbits < 24 {
                                cmd |= u32::from(!host_low) << nbits;
                            }
                            nbits += 1;
                            if nbits > 25 {
                                fail("more than 24 command bits".into());
                            }
                        }
                    }
                    State::Stopped => {
                        if fall {
                            card_low = !out[0];
                            k = 1;
                            st = State::Out;
                        }
                    }
                    State::Out => {
                        if fall {
                            if k < out.len() {
                                card_low = !out[k];
                                k += 1;
                            } else if k == out.len() {
                                card_low = false;
                                k += 1;
                                if !extra {
                                    st = State::Idle;
                                }
                            } else {
                                // The extra pulse that ends a read.
                                st = State::Idle;
                            }
                        }
                    }
                }
            }
            rst_prev = rst;
            clk_prev = clk;
            host_prev = host_low;
            let level = !(host_low || card_low);
            chip.uio_in = (chip.uio_in & !1) | u8::from(level);
        }));
        chip_idle(h);
        start(h, entry);
        let lines = capture(h, vec![output(0), output(1), Box::new(|chip: &Chip<'_>| chip.uio_in & 1 == 1)]);
        h.ticks(100 * US);
        let mut results = Vec::new();
        for (name, words, tail) in [
            ("atr", (host.atr)(), 2000 * US),
            ("read_main(0xF0)", (host.read_main)(0xF0), 8000 * US),
            ("read_protection", (host.read_protection)(), 3000 * US),
            ("atr", (host.atr)(), 2000 * US),
        ] {
            let rx = serve(h, &words, tail);
            results.push((name, (host.bytes)(&rx)));
        }
        if let Some(m) = fault.borrow().clone() {
            return Err(m);
        }
        let want = [ATR.to_vec(), mem_slice(0xF0), PROTECTION.to_vec(), ATR.to_vec()];
        for ((name, got), want) in results.iter().zip(want.iter()) {
            check(got == want, || format!("{name}: {got:02x?}, expected {want:02x?}"))?;
        }
        let text = sigrok("sle44xx", &lines.borrow(), 60_000_000, "sle44xx:rst=0:clk=1:io=2", "sle44xx=operations");
        let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ");
        let want = [
            format!("Answer To Reset: {}", hex(&ATR)),
            "read main memory, addr f0".to_string(),
            format!("Outgoing: {}", hex(&mem_slice(0xF0))),
            "read protection memory, addr 00".to_string(),
            format!("Outgoing: {}", hex(&PROTECTION)),
            format!("Answer To Reset: {}", hex(&ATR)),
        ];
        check(text == want, || format!("sigrok sle44xx read {text:?}, expected {want:?}"))
    })
}

fn mem_slice(from: usize) -> Vec<u8> {
    main_memory()[from..].to_vec()
}

fn chip_idle(h: &mut Harness<'_>) {
    h.chip.uio_in |= 1;
}
