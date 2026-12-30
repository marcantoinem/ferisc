//! Infrared: the programs of this family in
//! [docs/programs.md](../../docs/programs.md), on the whole chip.

use crate::bench::*;

/// Output of an IR receiver for NEC frames (low during a burst), `unit`
/// clocks per 562.5 us unit. `None` is a repeat code.
fn nec_wave(frames: &[Option<u32>], unit: usize) -> Vec<bool> {
    let mut wave = vec![true; 20 * unit];
    let level = |wave: &mut Vec<bool>, high: bool, units: usize| {
        wave.extend(std::iter::repeat_n(high, units * unit))
    };
    for frame in frames {
        level(&mut wave, false, 16);
        match frame {
            Some(word) => {
                level(&mut wave, true, 8);
                for i in 0..32 {
                    level(&mut wave, false, 1);
                    level(&mut wave, true, if word >> i & 1 == 1 { 3 } else { 1 });
                }
            }
            None => level(&mut wave, true, 4),
        }
        level(&mut wave, false, 1);
        level(&mut wave, true, 70);
    }
    wave
}

/// Bursts (number of carrier pulses) and spaces (low steps between
/// bursts) of an IR LED output, `step` clocks a step.
fn ir_segments(samples: &[bool], step: usize) -> Vec<(bool, usize)> {
    let r = runs(samples);
    let mut out: Vec<(bool, usize)> = Vec::new();
    // Drop the idle line before the first burst and after the last one.
    let first = r.iter().position(|x| x.0).unwrap_or(r.len());
    for &(high, n) in &r[first..] {
        if high {
            match out.last_mut() {
                Some((true, count)) => *count += 1,
                _ => out.push((true, 1)),
            }
        } else if n > 2 * step {
            out.push((false, n / step));
        }
    }
    if matches!(out.last(), Some((false, _))) {
        out.pop();
    }
    out
}

#[test]
fn nec_remote_frames() -> TestResult {
    use ferisc::programs::nec;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    let program = nec::rx();
    h.load(&program);
    // 50 clocks per step, 400 per unit: time scaled down from CLKDIV 4218
    // at 60 MHz.
    h.configure(
        3,
        &program,
        SmSetup {
            clkdiv: 49,
            pins: Pins {
                in_base: 8,
                jmp_pin: 8,
                ..Pins::default()
            },
        },
    );
    let nec = |address: u8, command: u8| u32::from_le_bytes([address, !address, command, !command]);
    let first = nec(0x04, 0x08);
    let extended = 0x1234 | u32::from(0x5Au8) << 16 | u32::from(!0x5Au8) << 24;
    let mut wave = nec_wave(&[Some(first), None, None], 400);
    // A short burst in the middle of nowhere: not a leader.
    wave.extend([vec![false; 2 * 400], vec![true; 40 * 400]].concat());
    wave.extend(nec_wave(&[Some(extended)], 400));
    // A receiver that lengthens bursts by 100 us (70 clocks here), as IR
    // receivers do, at the expense of the spaces.
    let mut distorted = Vec::new();
    for (level, n) in runs(&nec_wave(&[Some(first)], 400)) {
        distorted.extend(std::iter::repeat_n(
            level,
            if level { n - 70 } else { n + 70 },
        ));
    }
    wave.extend(distorted);
    // A frame cut after its twelfth bit, then a whole one: the receiver
    // drops the first and reads the second from its leader.
    let cut = nec_wave(&[Some(extended)], 400);
    let twelve_bits: usize = runs(&cut)
        .iter()
        .take(3 + 2 * 12 + 1)
        .map(|&(_, n)| n)
        .sum();
    wave.extend(&cut[..twelve_bits]);
    wave.extend(vec![true; 70 * 400]);
    wave.extend(nec_wave(&[Some(!first)], 400));
    let length = wave.len() as u64;
    let start = h.cycle();
    h.set_external(move |chip, cycle| {
        let level = wave[((cycle - start).min(length - 1)) as usize];
        chip.ui_in = (chip.ui_in & !0b1000) | u8::from(level) << 3;
    });
    let ir = h.capture(vec![Probe::input(0)]);
    h.enable(0b1000);
    h.ticks(length as usize + 100);
    // sigrok reads the same waveform (400 clocks a 562.5 us unit).
    let got = Sigrok::decode("nec_rx", &ir.borrow(), 711_111, "ir_nec:ir=0", "ir_nec=addr:addr-inv:cmd:cmd-inv:repeat-code:warning");
    let frame = ["Address: 0x04", "Address#: 0xFB", "Command: 0x08", "Command#: 0xF7"];
    let mut expected = frame.to_vec();
    expected.extend(["Repeat code", "Repeat code"]);
    // An extended address (16 bits) is an inverse error to sigrok.
    expected.extend(["Address: 0x34", "Address#: 0x12", "Address# error: 0x1234", "Command: 0x5A", "Command#: 0xA5"]);
    expected.extend(frame);
    // The cut frame, then the inverted one.
    expected.extend(["Address: 0x34", "Address: 0xFB", "Address#: 0x04", "Command: 0xF7", "Command#: 0x08"]);
    // sigrok takes the idle line at the start of the capture for the
    // pause of a repeat code.
    assert_eq!(got[0], "Repeat code");
    assert_eq!(got[1..], expected);
    let words: Vec<u32> = (0..4).map(|_| h.read(Reg::rxf(3))).collect();
    assert_eq!(words, [first, nec::REPEAT, nec::REPEAT, extended]);
    assert_eq!(h.read(Reg::rxf(3)), first, "the distorted frame");
    assert_eq!(
        h.read(Reg::rxf(3)),
        !first,
        "the frame after the one cut short"
    );
    assert_eq!(h.read(Reg::FSTAT) >> 11 & 1, 1, "nothing for the glitch");
    Ok(())
}

#[test]
fn ir_remote_frames() -> TestResult {
    use programs::{ir, pulse};
    // Carrier of 3 steps (1 high, 2 low) at CLKDIV 3; a demodulating
    // receiver (low while it sees the carrier) on GPIO 9, timed by
    // pulse::levels on SM1.
    let tx = ir::tx(1, 2);
    let levels = pulse::levels();
    let frames = [ir::rc5(true, 5, 0x35), ir::sirc(21, 1, 5), ir::nec(0x04, 0x08), ir::nec_repeat()];
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &levels);
        h.configure(0, &tx, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, ..Pins::default() } });
        h.configure(1, &levels, SmSetup { clkdiv: 0, pins: Pins { in_base: 9, jmp_pin: 9, ..Pins::default() } });
        let mut last_high: Option<u64> = None;
        h.set_external(move |chip, cycle| {
            if chip.output(0) {
                last_high = Some(cycle);
            }
            chip.drive(1, last_high.is_none_or(|t| cycle - t > 16));
        });
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = lines.clone();
        h.set_monitor(move |chip, _| sink.borrow_mut().push((chip.output(0), chip.ui_in >> 4 & 1 == 1)));
        h.enable(0b11);
        let mut units = Vec::new();
        for words in &frames {
            let from = lines.borrow().len();
            let drain = |h: &mut Harness<'_>, units: &mut Vec<u32>| {
                while h.read(Reg::FSTAT) >> 9 & 1 == 0 {
                    units.push(h.read(Reg::rxf(1)));
                }
            };
            h.feed(0, words, |h| drain(h, &mut units));
            let periods: u32 = words.iter().map(|w| (w >> 1) + 1).sum();
            let end = h.cycle() + 12 * periods as u64 + 300;
            while h.cycle() < end {
                h.ticks(50);
                drain(&mut h, &mut units);
            }
            let led: Vec<bool> = lines.borrow()[from..].iter().map(|x| x.0).collect();
            // Bursts are exact; a space is 6 steps longer (the last low
            // part of the burst before it, the segment's own 2 steps, the
            // next burst's 2 steps).
            let expected: Vec<(bool, usize)> = words
                .iter()
                .map(|&w| {
                    let n = (w >> 1) as usize + 1;
                    if w & 1 == 1 { (true, n) } else { (false, 3 * n + 6) }
                })
                .collect();
            assert_eq!(ir_segments(&led, 4), expected);
        }
        // The protocols' own timing.
        let rc5 = &frames[0];
        assert_eq!(rc5[0], ir::segment(true, 32), "RC5 starts with half a bit of burst");
        assert!(rc5.iter().all(|&w| matches!((w >> 1) + 1, 32 | 64)), "RC5 halves and whole bits");
        assert_eq!(frames[2][..2], [ir::segment(true, 342), ir::segment(false, 171)], "NEC leader");
        assert_eq!(frames[1][0], ir::segment(true, 96), "SIRC start burst");
        assert_eq!(frames[1].len(), 1 + 2 * 12);
        // The receiver's runs against the envelope it was given: a low run
        // of n units lasts 2n + 4 to 2n + 6 clocks, a high run 2n + 3 to
        // 2n + 5. The program started on
        // the idle (high) line: an empty low run, then the rest of the idle.
        let envelope = runs(&lines.borrow().iter().map(|x| x.1).collect::<Vec<_>>());
        let envelope: Vec<usize> = envelope[1..].iter().map(|r| r.1).collect();
        assert_eq!(units[0], 0);
        assert!(units.len() >= envelope.len() + 1, "{} runs for {}", units.len(), envelope.len());
        for (i, (&u, &len)) in units[2..].iter().zip(&envelope).enumerate() {
            let u = u as usize;
            // Low (burst) runs first.
            let min = if i % 2 == 0 { 2 * u + 4 } else { 2 * u + 3 };
            assert!(len >= min && len <= min + 2, "run {i}: {len} clocks, {u} units");
        }
    })
}

/// Plays each frame through `ir::tx` (a carrier period of 3 steps at
/// CLKDIV 7: 24 clocks) into a demodulating receiver model on GPIO 9,
/// timed by `pulse::levels`, and returns the envelope of each frame as
/// (burst, us) pieces, a carrier period being `1 / carrier_hz`.
fn ir_envelopes(h: &mut Harness<'_>, frames: &[Vec<u32>], carrier_hz: u32) -> Vec<Vec<(bool, u32)>> {
    use programs::{ir, pulse};
    let (tx, levels) = (ir::tx(1, 2), pulse::levels());
    h.load_into(0b01, &tx);
    h.load_into(0b10, &levels);
    h.configure(0, &tx, SmSetup { clkdiv: 7, pins: Pins { out_base: 8, ..Pins::default() } });
    h.configure(1, &levels, SmSetup { clkdiv: 0, pins: Pins { in_base: 9, jmp_pin: 9, ..Pins::default() } });
    let mut last_high: Option<u64> = None;
    h.set_external(move |chip, cycle| {
        if chip.output(0) {
            last_high = Some(cycle);
        }
        chip.drive(1, last_high.is_none_or(|t| cycle - t > 32));
    });
    // Quad writes: RC6 segments are only 16 carrier periods.
    h.set_quad(true);
    h.enable(0b11);
    let drain = |h: &mut Harness<'_>, words: &mut Vec<u32>| {
        while h.read(Reg::FSTAT) >> 9 & 1 == 0 {
            words.push(h.read(Reg::rxf(1)));
        }
    };
    let mut envelopes = Vec::new();
    // Runs alternate from the first word on, so their levels come from
    // the whole list.
    let mut words = Vec::new();
    for frame in frames {
        let from = words.len();
        h.feed(0, frame, |h| drain(h, &mut words));
        let periods: u32 = frame.iter().map(|w| (w >> 1) + 1).sum();
        // Past the frame, then 10 ms of idle line.
        let end = h.cycle() + 24 * (u64::from(periods) + u64::from(carrier_hz / 100)) + 300;
        while h.cycle() < end {
            h.ticks(200);
            drain(h, &mut words);
        }
        let us = |clocks: u32| (u64::from(clocks) * 1_000_000 / (24 * u64::from(carrier_hz))) as u32;
        let env: Vec<(bool, u32)> = pulse::runs(&words)[from..].iter().map(|&(high, clocks)| (!high, us(clocks))).collect();
        // From the first burst (the program's first word is an empty low
        // run, then the idle line).
        let first = env.iter().position(|p| p.0 && p.1 > 100).unwrap_or(env.len());
        envelopes.push(env[first..].to_vec());
    }
    envelopes
}

#[test]
fn jvc_remote_frames() -> TestResult {
    use programs::ir;
    Harness::with_chip(|mut h| {
        let frames = [ir::jvc(0x03, 0x17, false), ir::jvc(0x03, 0x17, true), ir::jvc(0xC5, 0x80, false)];
        assert_eq!(frames[0][..2], [ir::segment(true, 319), ir::segment(false, 160)], "JVC leader");
        let got = ir_envelopes(&mut h, &frames, 38_000);
        let decode = |env: &[(bool, u32)], leader| ir::decode_pulse_distance(env, leader, 526, 526, 1574, 16);
        assert_eq!(decode(&got[0], Some((8400, 4200))), Some(0x1703));
        assert_eq!(decode(&got[1], None), Some(0x1703), "repeat without a leader");
        assert_eq!(decode(&got[2], Some((8400, 4200))), Some(0x80C5));
        assert_eq!(decode(&got[1], Some((8400, 4200))), None, "a repeat is not a whole frame");
    })
}

#[test]
fn samsung_remote_frames() -> TestResult {
    use programs::ir;
    Harness::with_chip(|mut h| {
        let frames = [ir::samsung(0x07, 0x02), ir::samsung(0xE0, 0xE6)];
        let got = ir_envelopes(&mut h, &frames, 38_000);
        let decode = |env: &[(bool, u32)]| ir::decode_pulse_distance(env, Some((4500, 4500)), 560, 560, 1690, 32);
        assert_eq!(decode(&got[0]), Some(0xFD02_0707));
        assert_eq!(decode(&got[1]), Some(0x19E6_E0E0));
    })
}

#[test]
fn rc6_remote_frames() -> TestResult {
    use programs::ir;
    Harness::with_chip(|mut h| {
        let frames = [ir::rc6(false, 0x00, 0x0C), ir::rc6(true, 0x04, 0xFF), ir::rc6(false, 0xA5, 0x5A)];
        // Leader 6 T of burst, 2 T of space; a T is 16 periods at 36 kHz.
        assert_eq!(frames[0][..2], [ir::segment(true, 96), ir::segment(false, 32)]);
        let line = h.capture(vec![Probe::input(1)]);
        let got = ir_envelopes(&mut h, &frames, 36_000);
        assert_eq!(ir::decode_rc6(&got[0]), Some((false, 0x00, 0x0C)));
        assert_eq!(ir::decode_rc6(&got[1]), Some((true, 0x04, 0xFF)));
        assert_eq!(ir::decode_rc6(&got[2]), Some((false, 0xA5, 0x5A)));
        // sigrok's RC-6 decoder on the receiver's output (24 clocks a
        // 36 kHz period).
        let got = Sigrok::decode("rc6", &line.borrow(), 864_000, "ir_rc6:ir=0", "ir_rc6=togglebit:address:command");
        // (The line reads low until the receiver model starts: a stray
        // toggle bit first.)
        assert_eq!(got[0], "Toggle: 0");
        assert_eq!(got[1..], ["Toggle: 0", "Address: 00", "Data: 0C", "Toggle: 1", "Address: 04", "Data: FF", "Toggle: 0", "Address: A5", "Data: 5A"]);
    })
}

/// Plays level samples through `parallel::out` (one pin, GPIO 8, a sample
/// every `sample` clocks) looped to GPIO 9 and timed by `pulse::levels`:
/// the runs as (level, clocks), from the first high one.
pub(crate) fn key_line(h: &mut Harness<'_>, words: &[u32], sample: usize) -> Vec<(bool, u32)> {
    use programs::{parallel, pulse};
    let steps = 16;
    assert_eq!(sample % steps, 0);
    let (out, levels) = (parallel::out(1, steps as u8), pulse::levels());
    h.load_into(0b01, &out);
    h.load_into(0b10, &levels);
    h.configure(0, &out, SmSetup { clkdiv: (sample / steps - 1) as u16, pins: Pins { out_base: 8, ..Pins::default() } });
    h.configure(1, &levels, SmSetup { clkdiv: 0, pins: Pins { in_base: 9, jmp_pin: 9, ..Pins::default() } });
    h.set_external(|chip, _| {
        let level = chip.output(0);
        chip.drive(1, level);
    });
    h.enable(0b11);
    let mut got = Vec::new();
    let drain = |h: &mut Harness<'_>, got: &mut Vec<u32>| {
        while h.read(Reg::FSTAT) >> 9 & 1 == 0 {
            got.push(h.read(Reg::rxf(1)));
        }
    };
    h.feed(0, words, |h| drain(h, &mut got));
    let end = h.cycle() + (8 * 32 * sample) as u64 + 1000;
    while h.cycle() < end {
        h.ticks(500);
        drain(h, &mut got);
    }
    let runs = pulse::runs(&got);
    let first = runs.iter().position(|r| r.0).unwrap_or(runs.len());
    runs[first..].to_vec()
}

#[test]
fn ook_433_mhz_remote_codes() -> TestResult {
    use programs::ook;
    Harness::with_chip(|mut h| {
        // A sample (T = 350 us) every 64 clocks.
        let words = [ook::ev1527_words(0x5A3C1, 3), ook::ev1527_words(0xF00F8, 2)].concat();
        let runs = key_line(&mut h, &words, 64);
        let us: Vec<(bool, u32)> = runs.iter().map(|&(l, c)| (l, c * ook::EV1527_T_US / 64)).collect();
        assert_eq!(ook::decode_ev1527(&us), [0x5A3C1, 0x5A3C1, 0x5A3C1, 0xF00F8, 0xF00F8]);
        // The levels: sync, then 4 T a bit.
        let levels = ook::ev1527(0x800001);
        assert_eq!(levels.len(), 32 + 24 * 4);
        assert_eq!(levels[32..36], [true, true, true, false]);
        assert_eq!(levels[36..40], [true, false, false, false]);
    })
}
