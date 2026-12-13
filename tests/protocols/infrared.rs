//! Infrared: the programs of this family in
//! [docs/programs.md](../../docs/programs.md), on the whole chip.

use crate::common::*;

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
    let mut h = new_chip(&runtime)?;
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
    let start = h.cycle;
    h.external = Some(Box::new(move |chip, cycle| {
        let level = wave[((cycle - start).min(length - 1)) as usize];
        chip.ui_in = (chip.ui_in & !0b1000) | u8::from(level) << 3;
    }));
    let ir = capture(&mut h, vec![input(0)]);
    h.enable(0b1000);
    h.ticks(length as usize + 100);
    // sigrok reads the same waveform (400 clocks a 562.5 us unit).
    let got = sigrok("nec_rx", &ir.borrow(), 711_111, "ir_nec:ir=0", "ir_nec=addr:addr-inv:cmd:cmd-inv:repeat-code:warning");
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
    let words: Vec<u32> = (0..4).map(|_| h.read(reg::rxf(3))).collect();
    assert_eq!(words, [first, nec::REPEAT, nec::REPEAT, extended]);
    assert_eq!(h.read(reg::rxf(3)), first, "the distorted frame");
    assert_eq!(
        h.read(reg::rxf(3)),
        !first,
        "the frame after the one cut short"
    );
    assert_eq!(h.read(reg::FSTAT) >> 11 & 1, 1, "nothing for the glitch");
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
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &levels);
        h.configure(0, &tx, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, ..Pins::default() } });
        h.configure(1, &levels, SmSetup { clkdiv: 0, pins: Pins { in_base: 9, jmp_pin: 9, ..Pins::default() } });
        let mut last_high: Option<u64> = None;
        h.external = Some(Box::new(move |chip, cycle| {
            if out_pin(chip, 0) {
                last_high = Some(cycle);
            }
            drive(chip, 1, last_high.is_none_or(|t| cycle - t > 16));
        }));
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = lines.clone();
        h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push((out_pin(chip, 0), chip.ui_in >> 4 & 1 == 1))));
        h.enable(0b11);
        let mut units = Vec::new();
        for words in &frames {
            let from = lines.borrow().len();
            let drain = |h: &mut Harness<'_>, units: &mut Vec<u32>| {
                while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                    units.push(h.read(reg::rxf(1)));
                }
            };
            feed(&mut h, 0, words, |h| drain(h, &mut units));
            let periods: u32 = words.iter().map(|w| (w >> 1) + 1).sum();
            let end = h.cycle + 12 * periods as u64 + 300;
            while h.cycle < end {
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
