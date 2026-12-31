//! SAE J1850 VPW.

use crate::bench::*;

/// SAE J1850 VPW symbols of a frame (bytes with their CRC), in steps:
/// (level, length) from the start of frame to the last symbol.
fn vpw_symbols(bytes: &[u8], short: usize, long: usize, sof: usize) -> Vec<(bool, usize)> {
    let mut symbols = vec![(true, sof)];
    for (i, bit) in BitOrder::MsbFirst.to_bits(bytes).into_iter().enumerate() {
        let active = i % 2 == 1;
        // A 1 is a long passive or a short active symbol.
        symbols.push((active, if bit != active { long } else { short }));
    }
    symbols
}

#[test]
fn j1850_vpw_frames_loop_back() -> TestResult {
    use programs::j1850;
    // Steps of 10 clocks stand for the 4 us of a real bus (CLKDIV 239).
    const STEP: usize = 10;
    let (tx, rx) = (j1850::tx(), j1850::rx());
    assert_eq!(j1850::crc8(&[0x68, 0x6A, 0xF1, 0x01, 0x00]), 0x17, "OBD-II mode 1 PID 0 request");
    let messages: [&[u8]; 3] = [
        &[0x68, 0x6A, 0xF1, 0x01, 0x00],
        &[0x48, 0x6B, 0x10, 0x41, 0x00, 0xBE, 0x3F, 0xB8, 0x11],
        &[0xFF, 0x00, 0x55],
    ];
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        h.configure(0, &tx, SmSetup { clkdiv: 9, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.configure(1, &rx, SmSetup { clkdiv: 9, pins: Pins { in_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0))); // passive
        h.loop_back();
        let line = h.record(|chip| chip.output(0));
        let wire = h.capture(vec![Probe::output(0)]);
        h.enable(0b11);
        let mut got = Vec::new();
        for m in messages {
            h.feed(0, &j1850::frame(m), |h| h.drain(1, &mut got));
        }
        // A word per byte: the host reads them as they come.
        for _ in 0..30 * messages.len() {
            h.ticks(STEP * 100);
            h.drain(1, &mut got);
        }
        // The line: start of frame 200 us, symbols of 64 and 128 us, 312 us
        // of passive line before the next frame.
        let samples = line.borrow();
        let first = samples.iter().position(|&s| s).unwrap();
        let mut trace = runs(&samples[first..]);
        trace.pop(); // the idle line after the last frame
        let mut expected = Vec::new();
        for (i, m) in messages.iter().enumerate() {
            let bytes: Vec<u8> = m.iter().copied().chain([j1850::crc8(m)]).collect();
            expected.extend(vpw_symbols(&bytes, 16 * STEP, 32 * STEP, 50 * STEP));
            if i + 1 < messages.len() {
                // The last symbol is active: the end of data, end of frame
                // and separation follow, then the host's next frame.
                expected.push((false, 0));
            }
        }
        assert_eq!(trace.len(), expected.len());
        for (k, (&(level, n), &(want_level, want))) in trace.iter().zip(&expected).enumerate() {
            assert_eq!(level, want_level, "symbol {k}");
            if want == 0 {
                assert!(n >= 78 * STEP, "symbol {k}: {n} clocks between frames");
            } else {
                assert_eq!(n, want, "symbol {k}");
            }
        }
        // What the receiver read.
        let mut at = 0;
        for m in messages {
            let (message, used) = j1850::decode(&got[at..]).expect("a frame with its CRC");
            assert_eq!(message, m);
            at += used;
        }
        assert_eq!(at, got.len(), "nothing more: {got:x?}");
        // The first frame as sigrok's J1850 VPW decoder reads it, CRC
        // included, no timing warning. (This version of the decoder stops
        // at a mode 0x41 answer with data: tests/sigrok/ avoids those.)
        let s = Sigrok::decode_until_error("j1850_rx", &wire.borrow(), 2_500_000, "sae_j1850_vpw:data=0", "sae_j1850_vpw=sof:byte:ifs:warn");
        let expected: Vec<String> = messages
            .iter()
            .flat_map(|m| {
                let bytes = m.iter().copied().chain([j1850::crc8(m)]);
                std::iter::once("1x SOF".to_string()).chain(bytes.map(|b| format!("{b:02x}"))).chain(["EOF".to_string()])
            })
            .collect();
        assert_eq!(s, expected[..8]);
    })
}

#[test]
fn j1850_vpw_receiver_within_tolerances() -> TestResult {
    use programs::j1850;
    // A bus driven by a model, steps of 10 clocks for 4 us: the slowest
    // and fastest symbols of SAE J1850 (short 34 to 96 us, long 96 to
    // 163 us, start of frame 163 to 239 us), with a glitch between frames.
    const STEP: usize = 10;
    let message = [0x6C, 0x10, 0xF1, 0x22, 0x40, 0x00];
    let bytes: Vec<u8> = message.iter().copied().chain([j1850::crc8(&message)]).collect();
    let mut wave: Vec<bool> = vec![false; 100 * STEP];
    let push = |wave: &mut Vec<bool>, symbols: Vec<(bool, usize)>| {
        for (level, n) in symbols {
            wave.extend(std::iter::repeat_n(level, n));
        }
        wave.extend(std::iter::repeat_n(false, 90 * STEP)); // end of data and frame
    };
    // Fast: 56 / 108 us, start of frame 170 us (1 us = 2.5 clocks).
    push(&mut wave, vpw_symbols(&bytes, 140, 270, 425));
    wave.extend(std::iter::repeat_n(true, 20 * STEP)); // 80 us glitch: no start of frame
    wave.extend(std::iter::repeat_n(false, 90 * STEP));
    // Slow: 84 / 156 us, start of frame 236 us.
    push(&mut wave, vpw_symbols(&bytes, 210, 390, 590));
    let rx = j1850::rx();
    Harness::with_chip(|mut h| {
        h.load(&rx);
        h.configure(0, &rx, SmSetup { clkdiv: 9, pins: Pins { in_base: 8, ..Pins::default() } });
        h.enable(1);
        // The wave starts now.
        let (source, start) = (wave.clone(), h.cycle());
        h.set_external(move |chip, cycle| {
            let level = source.get((cycle - start) as usize).copied().unwrap_or(false);
            chip.drive(0, level);
        });
        let mut got = Vec::new();
        while ((h.cycle() - start) as usize) < wave.len() + 1000 {
            h.ticks(2000);
            h.drain(0, &mut got);
        }
        let (first, used) = j1850::decode(&got).expect("fast frame");
        let (second, rest) = j1850::decode(&got[used..]).unwrap_or_else(|e| panic!("slow frame: {e:?} {got:x?}"));
        assert_eq!((first.as_slice(), second.as_slice()), (&message[..], &message[..]));
        assert_eq!(used + rest, got.len(), "the glitch made no frame: {got:x?}");
    })
}
