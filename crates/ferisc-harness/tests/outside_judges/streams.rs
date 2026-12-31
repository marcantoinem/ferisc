//! Bit streams: HDLC and PDM.

use crate::bench::*;

#[test]
fn hdlc() -> TestResult {
    use programs::hdlc;
    let program = hdlc::tx();
    let payloads: [&[u8]; 3] = [
        b"123456789",
        &[0xFF, 0xFF, 0x7E, 0x00, 0xF8],
        &[0x03, 0x3F, 0x00, 0x55],
    ];
    Harness::with_chip(|mut h| {
        h.load(&program);
        // 25 clocks a step, 4 steps a bit: 100 samples a bit.
        h.configure(
            0,
            &program,
            SmSetup {
                clkdiv: 24,
                pins: Pins {
                    out_base: 8,
                    set_base: 8,
                    ..Pins::default()
                },
            },
        );
        h.exec(0, instr!(set(pins, 1)));
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        for payload in payloads {
            h.write(Reg::txf(0), 8 * payload.len() as u32 - 1);
            // First bit at the bottom: bytes little end first.
            for chunk in payload.chunks(4) {
                let mut word = [0; 4];
                word[..chunk.len()].copy_from_slice(chunk);
                h.write(Reg::txf(0), u32::from_le_bytes(word));
            }
            h.ticks(100 * (payload.len() * 10 + 60));
        }
        // The program sends no clock: the test recovers one from the data,
        // every edge being a bit boundary (stuffing keeps them coming): high
        // for the middle half of each bit, so both its edges are far from
        // the data's.
        let data: Vec<bool> = line.borrow().iter().map(|&s| s & 1 == 1).collect();
        let mut anchor = 0;
        let lines: Vec<u16> = data
            .iter()
            .enumerate()
            .map(|(i, &d)| {
                if i > 0 && d != data[i - 1] {
                    anchor = i;
                }
                let clk = (25..75).contains(&((i - anchor) % 100));
                u16::from(clk) | u16::from(d) << 1
            })
            .collect();
        // The idle ones between frames read as an abort. A frame shows when
        // its closing flag comes: flags, the transfer
        // and its CRC-16 (the decoder would add "BAD CRC!"), the payload.
        let got = judge(
            "hdlc",
            &lines,
            1_000_000,
            "hdlc:clk=0:data=1:cpol=0",
            "hdlc=data-type:warning:transfer",
        );
        let mut expected = vec!["FLAG".to_string()];
        for (i, payload) in payloads.iter().enumerate() {
            if i > 0 {
                expected.extend(["ABORT".into(), "FLAG".into()]);
            }
            let bytes: Vec<String> = payload.iter().map(|b| format!("{b:02X}")).collect();
            expected.extend([
                "FLAG".into(),
                "TRANSFER".into(),
                "CRC".into(),
                bytes.join(" "),
            ]);
        }
        assert_eq!(got, expected);
    })
}

/// First-order sigma-delta of a constant `level` (-1 to 1): `n` bits.
fn pdm_bits(level: f64, n: usize) -> Vec<bool> {
    let mut acc = 0.0;
    (0..n)
        .map(|_| {
            let bit = acc >= 0.0;
            acc += level - if bit { 1.0 } else { -1.0 };
            bit
        })
        .collect()
}

/// The level (-1 to 1) a stream of PDM bits ('0', '1') stands for.
fn pdm_level(bits: &str) -> f64 {
    2.0 * bits.chars().filter(|&c| c == '1').count() as f64 / bits.len() as f64 - 1.0
}

#[test]
fn pdm_microphone() -> TestResult {
    use programs::pdm;
    // A PDM microphone at a constant level of 0.4: clock on GPIO 8 from
    // pdm::mic, data on input GPIO 8, its next bit put out as the clock
    // falls. The community PDM decoder reads a bit at every rising edge
    // (its own amplitude filter is not used: with this SciPy it filters
    // each block of 10 bits alone, and its values follow the edges of the
    // block, not the level).
    let program = pdm::mic();
    let level = 0.4;
    let bits = pdm_bits(level, 32 * 400);
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { side_base: 8, in_base: 8, ..Pins::default() } });
        let (list, mut next, mut clock) = (bits.clone(), 0usize, false);
        h.set_external(move |chip, _| {
            let c = chip.output(0);
            if clock && !c {
                chip.drive(0, list.get(next).copied().unwrap_or(false));
                next += 1;
            }
            clock = c;
        });
        let lines = h.capture(vec![Probe::output(0), Probe::new(|chip: &Chip<'_>| chip.ui_in >> 3 & 1 == 1)]);
        h.enable(1);
        let mut words = Vec::new();
        for _ in 0..30 {
            h.ticks(8 * 32);
            h.drain(0, &mut words);
        }
        let stream: Vec<char> = words.iter().flat_map(|&w| (0..32).rev().map(move |i| if w >> i & 1 == 1 { '1' } else { '0' })).collect();
        let seen = judge("pdm_mic_bits", &lines.borrow(), 15_000_000, "pdm:clk=0:dat=1", "pdm=right_bit");
        let seen: String = seen.concat();
        let stream: String = stream.into_iter().collect();
        assert!(stream.len() >= 32 * 20, "{} bits read", stream.len());
        assert!(seen.contains(&stream[..32 * 20]), "program bits not in the judge's:\n{}\n{}", &stream[..96], &seen[..96.min(seen.len())]);
        let at = seen.find(&stream[..32 * 20]).expect("checked above");
        let measured = pdm_level(&seen[at..at + stream.len()]);
        assert!((measured - level).abs() < 0.02, "judge's bits: level {measured}");
    })
}

#[test]
fn pdm_output() -> TestResult {
    use programs::pdm;
    // pdm::out plays a PDM stream (one bit a step, here 16 clocks) of two
    // levels, 0.5 then -0.3, after a word of alternating bits. The test adds
    // the bit clock a PDM receiver would use (rising in mid-bit); the
    // community PDM decoder reads the bits at that clock.
    let program = pdm::out();
    let parts = [(0.5f64, 32 * 24usize), (-0.3, 32 * 24)];
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 15, pins: Pins { out_base: 8, ..Pins::default() } });
        let line = h.capture(vec![Probe::output(0)]);
        let mut words = vec![0xAAAA_AAAAu32];
        for &(level, n) in &parts {
            let bits = pdm_bits(level, n);
            words.extend(bits.chunks(32).map(|c| c.iter().fold(0u32, |w, &b| w << 1 | u32::from(b))));
        }
        h.enable(1);
        h.feed(0, &words, |_| {});
        h.ticks(32 * 32 * 4);
        let samples = line.borrow();
        let first = samples.iter().position(|&s| s & 1 == 1).expect("output starts");
        let with_clock: Vec<u16> = samples[first..]
            .iter()
            .enumerate()
            .map(|(i, &s)| s | u16::from(i % 16 >= 8) << 1)
            .collect();
        // Every bit, played without a gap: the judge's bits, read at the
        // clock, are the words' bits.
        let seen: String = judge("pdm_out_bits", &with_clock, 1_875_000, "pdm:clk=1:dat=0", "pdm=right_bit").concat();
        let sent: String = words.iter().flat_map(|&w| (0..32).rev().map(move |i| if w >> i & 1 == 1 { '1' } else { '0' })).collect();
        let at = seen.find(&sent[..sent.len() - 32]).expect("the judge reads every bit played, without a gap");
        for (k, &(level, n)) in parts.iter().enumerate() {
            let from = at + 32 + k * n;
            // (the last word may still be playing)
            let measured = pdm_level(&seen[from..from + n - 32]);
            assert!((measured - level).abs() < 0.02, "level {level}: judge's bits {measured}");
        }
    })
}
