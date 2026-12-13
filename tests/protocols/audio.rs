//! Audio and time codes: the programs of this family in
//! [docs/programs.md](../../docs/programs.md), on the whole chip.

use crate::common::*;

/// An I2S receiver: samples (LRCLK, data) on rising BCLK (bit 0 of each
/// sample, LRCLK bit 1, data bit 2); a 16-bit word starts one bit after
/// LRCLK changes. Returns (right channel, word).
fn i2s_words(samples: &[u8]) -> Vec<(bool, u16)> {
    let mut edges = Vec::new();
    for w in samples.windows(2) {
        if w[0] & 1 == 0 && w[1] & 1 == 1 {
            edges.push((w[1] >> 1 & 1 == 1, w[1] >> 2 & 1 == 1));
        }
    }
    let mut words: Vec<(bool, u16)> = Vec::new();
    let mut k = 1;
    while k + 16 < edges.len() {
        if edges[k].0 != edges[k - 1].0 {
            let right = edges[k].0;
            assert!(edges[k..k + 16].iter().all(|e| e.0 == right) || k + 16 == edges.len());
            let value = edges[k + 1..=k + 16]
                .iter()
                .fold(0u16, |v, e| v << 1 | u16::from(e.1));
            words.push((right, value));
            k += 16;
        } else {
            k += 1;
        }
    }
    words
}

/// An I2S ADC: puts the next bit out when BCLK (GPIO 8) falls, the MSB of a
/// channel one BCLK after LRCLK (GPIO 9) changes, on input GPIO 8.
fn i2s_adc(samples: Vec<(u16, u16)>) -> impl FnMut(&mut Chip<'_>, u64) {
    let (mut bclk, mut lr) = (false, false);
    let (mut word, mut index) = (0u16, 16usize);
    let mut next = [0usize; 2];
    let mut start = false;
    move |chip, _| {
        let (b, l) = (out_pin(chip, 0), out_pin(chip, 1));
        if bclk && !b {
            if start {
                let channel = usize::from(l);
                let (left, right) = samples.get(next[channel]).copied().unwrap_or((0, 0));
                word = if l { right } else { left };
                next[channel] += 1;
                index = 0;
                start = false;
            }
            if l != lr {
                start = true;
            }
            lr = l;
            let bit = index < 16 && word >> (15 - index) & 1 == 1;
            index += 1;
            drive(chip, 0, bit);
        }
        bclk = b;
    }
}

/// Decodes S/PDIF half cells: (preamble, 28 slot bits) per subframe.
fn spdif_decode(cells: &[bool]) -> Vec<(char, u32)> {
    let mut out = Vec::new();
    // Find the first preamble: three equal half cells.
    let mut i = (2..cells.len()).find(|&i| cells[i] == cells[i - 1] && cells[i] == cells[i - 2]).expect("a preamble") - 2;
    while i + 64 <= cells.len() {
        let p: Vec<bool> = cells[i..i + 8].iter().map(|&c| c ^ cells[i]).collect();
        // Relative to its first cell: B 1110 1000 -> 0001 0111 etc.
        let kind = match p.iter().fold(0u8, |v, &b| v << 1 | u8::from(b)) {
            0b0001_0111 => 'B',
            0b0001_1101 => 'M',
            0b0001_1011 => 'W',
            other => panic!("bad preamble {other:08b} at {i}"),
        };
        let mut bits = 0u32;
        for b in 0..28 {
            let (a, c) = (cells[i + 8 + 2 * b], cells[i + 9 + 2 * b]);
            assert_ne!(a, cells[i + 7 + 2 * b], "a transition starts every bit");
            bits |= u32::from(a != c) << b;
        }
        out.push((kind, bits));
        i += 64;
    }
    out
}

#[test]
fn i2s_stereo_samples() -> TestResult {
    use ferisc::programs::i2s;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = i2s::tx(16);
    h.load(&program);
    // BCLK on GPIO 8, LRCLK 9, data 10; 2 clocks per step, BCLK = clk / 4.
    h.configure(
        1,
        &program,
        SmSetup {
            clkdiv: 1,
            pins: Pins {
                side_base: 8,
                out_base: 10,
                ..Pins::default()
            },
        },
    );
    let pins = Rc::new(RefCell::new(Vec::<u8>::new()));
    let sink = pins.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 0b111)
    }));
    let frames: [(u16, u16); 4] = [
        (0x8001, 0x7FFE),
        (0x1234, 0xFEDC),
        (0x0000, 0xFFFF),
        (0xA5A5, 0x5A5A),
    ];
    for (left, right) in frames {
        h.write(reg::txf(1), u32::from(left) << 16 | u32::from(right));
    }
    h.enable(0b10);
    h.ticks(4 * 32 * 4 + 200);

    let samples = pins.borrow();
    let words = i2s_words(&samples);
    // The first left sample has no LRCLK edge before it, as after any start:
    // a receiver takes the words from the first edge on.
    let expected: Vec<(bool, u16)> = frames
        .iter()
        .flat_map(|&(l, r)| [(false, l), (true, r)])
        .skip(1)
        .collect();
    assert_eq!(&words[..expected.len()], &expected[..]);
    // BCLK is a square wave: 2 clocks high, 2 low.
    let start = samples.iter().position(|&s| s & 1 == 1).unwrap();
    for (i, run) in runs(
        &samples[start..start + 4 * 32 * 4]
            .iter()
            .map(|&s| s & 1 == 1)
            .collect::<Vec<_>>(),
    )
    .iter()
    .enumerate()
    {
        assert_eq!(run.1, 2, "BCLK half period {i}");
    }
    Ok(())
}

#[test]
fn i2s_exact_48_khz() -> TestResult {
    // 48 kHz, 16 bits: steps at 3.072 MHz, 19.53125 clocks at 60 MHz. With
    // the fractional divider every frame takes exactly 1,250 clocks.
    use ferisc::programs::i2s;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = i2s::tx(16);
    h.load(&program);
    let pins = Pins {
        side_base: 8,
        out_base: 10,
        ..Pins::default()
    };
    h.configure_at(1, &program, i2s::step_hz(48_000, 16), pins);
    assert_eq!(h.read(reg::clkdiv(1)), 0x0088_0012);
    let samples = Rc::new(RefCell::new(Vec::<u8>::new()));
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 0b111)
    }));
    let frames: Vec<(u16, u16)> = (0..8u16).map(|i| (0x1111 * i, !(0x0F0F * i))).collect();
    for &(left, right) in &frames {
        h.write(reg::txf(1), u32::from(left) << 16 | u32::from(right));
    }
    h.enable(0b10);
    h.ticks(8 * 1250 + 300);
    let samples = samples.borrow();

    let expected: Vec<(bool, u16)> = frames
        .iter()
        .flat_map(|&(l, r)| [(false, l), (true, r)])
        .skip(1)
        .collect();
    assert_eq!(&i2s_words(&samples)[..expected.len()], &expected[..]);
    // LRCLK falls once a frame, exactly every 1,250 clocks (48 kHz).
    let falls: Vec<usize> = samples
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w[0] & 2 != 0 && w[1] & 2 == 0)
        .map(|(i, _)| i)
        .collect();
    assert!(falls.len() >= 6, "{} frames", falls.len());
    for w in falls.windows(2) {
        assert_eq!(w[1] - w[0], 1250, "frame period");
    }
    // BCLK half periods are 19 or 20 clocks (one step each).
    let first = falls[0];
    let bclk: Vec<bool> = samples[first..falls[falls.len() - 1]].iter().map(|&s| s & 1 == 1).collect();
    let halves = runs(&bclk);
    assert!(
        halves[1..halves.len() - 1].iter().all(|r| r.1 == 19 || r.1 == 20),
        "BCLK half periods: {:?}",
        &halves[..8]
    );
    Ok(())
}

#[test]
fn pdm_microphone_and_output() -> TestResult {
    use programs::pdm;
    let mic = pdm::mic();
    let out = pdm::out();
    let pattern = [0xF0F0_3C5Au32, 0x1234_5678, 0xFFFF_0000];
    with_chip(|mut h| {
        h.load_into(0b01, &mic);
        h.load_into(0b10, &out);
        // Microphone clock on GPIO 8, data on input GPIO 8; output on GPIO 9.
        h.configure(0, &mic, SmSetup { clkdiv: 3, pins: Pins { side_base: 8, in_base: 8, ..Pins::default() } });
        h.configure(1, &out, SmSetup { clkdiv: 1, pins: Pins { out_base: 9, ..Pins::default() } });
        // The microphone puts its next bit out when the clock falls.
        let bits: Vec<bool> = pattern.iter().flat_map(|&w| (0..32).rev().map(move |i| w >> i & 1 == 1)).collect();
        let mut next = 0usize;
        let mut clock = false;
        h.external = Some(Box::new(move |chip, _| {
            let c = out_pin(chip, 0);
            if clock && !c {
                drive(chip, 0, bits.get(next).copied().unwrap_or(false));
                next += 1;
            }
            clock = c;
        }));
        let line = record(&mut h, |chip| out_pin(chip, 1));
        for w in pattern {
            h.write(reg::txf(1), w);
        }
        h.enable(0b11);
        h.ticks(3 * 32 * 8 + 200);
        // The first falling edge comes after the first sample: words are
        // one bit late at the start, so look for the pattern.
        let words = read_words(&mut h, 0, 3);
        let stream: Vec<bool> = words.iter().flat_map(|&w| (0..32).rev().map(move |i| w >> i & 1 == 1)).collect();
        let expect: Vec<bool> = pattern.iter().flat_map(|&w| (0..32).rev().map(move |i| w >> i & 1 == 1)).collect();
        assert!(
            stream.windows(64).any(|w| w == &expect[..64]),
            "microphone bits {words:08x?}"
        );
        // Output: one bit per step of 2 clocks.
        let samples = line.borrow();
        let first = samples.iter().position(|&s| s).unwrap();
        let got: Vec<bool> = (0..96).map(|i| samples[first + 2 * i]).collect();
        assert_eq!(&got[..], &expect[..96]);
    })
}

#[test]
fn i2s_receiver() -> TestResult {
    use programs::i2s;
    let program = i2s::rx(16);
    let samples: Vec<(u16, u16)> = (0..6u16).map(|i| (0x1357 ^ (i * 0x1111), 0x8000 | i)).collect();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(3, &program, SmSetup { clkdiv: 1, pins: Pins { side_base: 8, in_base: 8, ..Pins::default() } });
        h.external = Some(Box::new(i2s_adc(samples.clone())));
        let lines = capture(&mut h, vec![output(0), output(1), input(0)]);
        h.enable(0b1000);
        h.ticks(7 * 32 * 8 + 100);
        // sigrok reads the bus the receiver clocked: the same pairs.
        let got = sigrok("i2s_rx", &lines.borrow(), 60_000_000, "i2s:sck=0:ws=1:sd=2", "i2s=left:right");
        let pairs: Vec<String> = (0..5)
            .flat_map(|i| [format!("Left channel: {:08X}", samples[i].0), format!("Right channel: {:08X}", samples[i + 1].1)])
            .collect();
        assert!(got.windows(10).any(|w| w == &pairs[..]), "sigrok: {got:?}");
        let words = read_words(&mut h, 3, 6);
        // The ADC's first frame has no LRCLK edge before its left sample.
        // Its first channel is a right one, so each left sample i goes out
        // just before right sample i + 1, which the frame word pairs.
        let expected: Vec<u32> = (0..4).map(|i| u32::from(samples[i].0) << 16 | u32::from(samples[i + 1].1)).collect();
        assert!(
            words.windows(4).any(|w| w == &expected[..]),
            "frames {words:08x?}, expected {expected:08x?}"
        );
        assert_eq!(i2s::rx_step_hz(48_000, 16), 6_144_000);
    })
}

#[test]
fn tdm_frames() -> TestResult {
    use programs::tdm;
    // 4 slots of 16 bits: BCLK GPIO 8, FSYNC GPIO 9, data GPIO 10.
    let program = tdm::tx(4, 16);
    let slots: Vec<u16> = (0..16u16).map(|i| 0x1111u16.wrapping_mul(i) ^ 0x8001).collect();
    let frames = Rc::new(RefCell::new(Vec::new()));
    let sink = frames.clone();
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { side_base: 8, out_base: 10, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        // A receiver: reads data and FSYNC as BCLK rises.
        let (mut bclk, mut bits) = (false, None::<Vec<bool>>);
        let mut syncs = 0usize;
        h.external = Some(Box::new(move |chip, _| {
            let now = out_pin(chip, 0);
            if now && !bclk {
                let (sync, data) = (out_pin(chip, 1), out_pin(chip, 2));
                if sync {
                    syncs += 1;
                    if let Some(b) = bits.take() {
                        sink.borrow_mut().push((syncs, b));
                    }
                    bits = Some(Vec::new());
                }
                if let Some(b) = bits.as_mut() {
                    b.push(data);
                }
            }
            bclk = now;
        }));
        h.enable(1);
        feed(&mut h, 0, &slots.iter().map(|&s| u32::from(s) << 16).collect::<Vec<_>>(), |_| {});
        h.ticks(5 * 64 * 2);
        let f = frames.borrow();
        // Whole frames of 64 bits, each FSYNC pulse one bit long.
        let words: Vec<u16> = f
            .iter()
            .take(3)
            .flat_map(|(_, b)| {
                assert_eq!(b.len(), 64, "64 bits between frame syncs");
                b.chunks(16).map(|c| c.iter().fold(0u16, |v, &x| v << 1 | u16::from(x))).collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(words, slots[..12]);
        assert_eq!(tdm::step_hz(48_000, 8, 32), 24_576_000);
    })
}

#[test]
fn spdif_frames() -> TestResult {
    use programs::spdif;
    let program = spdif::tx();
    let samples: Vec<(i32, i32)> = (0..6).map(|i| (i * 0x10_0001 - 0x40_0000, -i - 1)).collect();
    let status = spdif::consumer_status(48_000);
    let words = spdif::encode(&samples, &status);
    assert_eq!(words.len(), 6 * 4);
    with_chip(|mut h| {
        h.load(&program);
        // Half cells of 4 clocks, so that the host keeps up in simulation.
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, ..Pins::default() } });
        let line = record(&mut h, |chip| out_pin(chip, 0));
        feed(&mut h, 0, &words[..8], |_| {});
        h.enable(1);
        feed(&mut h, 0, &words[8..], |_| {});
        h.ticks(1200);
        let l = line.borrow();
        let start = l.iter().position(|&x| x).unwrap();
        let cells: Vec<bool> = l[start..].iter().step_by(4).take(words.len() * 32).copied().collect();
        let sub = spdif_decode(&cells);
        assert!(sub.len() >= 12);
        for (n, &(left, right)) in samples.iter().enumerate() {
            let (l, r) = (sub[2 * n], sub[2 * n + 1]);
            assert_eq!(l.0, if n == 0 { 'B' } else { 'M' });
            assert_eq!(r.0, 'W');
            for (bits, sample) in [(l.1, left), (r.1, right)] {
                assert_eq!(bits & 0xFF_FFFF, sample as u32 & 0xFF_FFFF);
                assert_eq!(bits.count_ones() % 2, 0, "even parity");
                assert_eq!(bits >> 24 & 1, 0, "valid");
                // Channel status bit n of the block.
                assert_eq!(bits >> 26 & 1, u32::from(status[n / 8] >> (n % 8) & 1), "status bit {n}");
            }
        }
        assert_eq!(spdif::step_hz(48_000), 6_144_000);
    })
}

#[test]
fn ltc_timecode() -> TestResult {
    use programs::{ltc, spdif};
    use ltc::Timecode;
    let program = spdif::tx();
    let frames = [
        (Timecode { hours: 23, minutes: 59, seconds: 59, frames: 29 }, 0x1234_5678u32),
        (Timecode { hours: 0, minutes: 0, seconds: 0, frames: 0 }, 0),
    ];
    let words = ltc::encode(&frames);
    assert_eq!(words.len(), 10);
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, ..Pins::default() } });
        let line = record(&mut h, |chip| out_pin(chip, 0));
        for &w in &words[..8] {
            h.write(reg::txf(0), w);
        }
        h.enable(1);
        feed(&mut h, 0, &words[8..], |_| {});
        h.ticks(1400);
        // A biphase-mark decoder: a transition at every bit boundary, a 1
        // has one more in its middle.
        let l = line.borrow();
        let start = l.iter().position(|&x| x).unwrap();
        let cells: Vec<bool> = l[start..].iter().step_by(4).take(320).copied().collect();
        let mut prev = false;
        let mut bits = Vec::new();
        for c in cells.chunks(2) {
            assert_ne!(c[0], prev, "a transition starts every bit");
            bits.push(c[0] != c[1]);
            prev = c[1];
        }
        for (i, (tc, _)) in frames.iter().enumerate() {
            let b: [bool; 80] = bits[80 * i..80 * (i + 1)].try_into().unwrap();
            assert_eq!(ltc::decode(&b), Some(*tc));
            assert_eq!(b.iter().filter(|&&x| !x).count() % 2, 0, "polarity correction");
        }
        assert_eq!(ltc::step_hz(30), 4_800);
    })
}

#[test]
fn irig_b_frames() -> TestResult {
    use programs::{irig, spdif};
    use irig::{Symbol, Time};
    let program = spdif::tx();
    let times = [Time { day: 345, hours: 16, minutes: 59, seconds: 58 }, Time { day: 1, hours: 0, minutes: 0, seconds: 0 }];
    let words = irig::encode(&times);
    with_chip(|mut h| {
        h.load(&program);
        // Cells of 4 clocks instead of 1 ms.
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, ..Pins::default() } });
        let line = record(&mut h, |chip| out_pin(chip, 0));
        feed(&mut h, 0, &words[..8], |_| {});
        h.enable(1);
        feed(&mut h, 0, &words[8..], |_| {});
        h.ticks(1500);
        // A decoder: the width of each high pulse, every 10 cells.
        let l = line.borrow();
        let start = l.iter().position(|&x| x).unwrap();
        let cells: Vec<bool> = l[start..].iter().step_by(4).take(2000).copied().collect();
        let symbols: Vec<Symbol> = cells
            .chunks(10)
            .map(|c| {
                let high = c.iter().take_while(|&&x| x).count();
                assert!(c[high..].iter().all(|&x| !x), "one pulse per bit");
                match high {
                    2 => Symbol::Zero,
                    5 => Symbol::One,
                    8 => Symbol::Position,
                    other => panic!("pulse of {other} ms"),
                }
            })
            .collect();
        for (i, &t) in times.iter().enumerate() {
            let s: [Symbol; 100] = symbols[100 * i..100 * (i + 1)].try_into().unwrap();
            assert_eq!(irig::decode(&s), Some(t));
        }
        // A frame starts after two position identifiers in a row.
        assert_eq!((symbols[99], symbols[100]), (Symbol::Position, Symbol::Position));
    })
}

#[test]
fn dcf77_time_signal() -> TestResult {
    use programs::{dcf77, dcf77::Time, parallel};
    with_chip(|mut h| {
        let first = Time { minute: 59, hour: 23, day: 31, weekday: 4, month: 12, year: 26, summer: false };
        let second = Time { minute: 0, hour: 0, day: 1, weekday: 5, month: 1, year: 27, summer: false };
        let summer = Time { minute: 42, hour: 13, day: 14, weekday: 3, month: 7, year: 27, summer: true };
        // 100 ms a sample, 32 clocks here: the receiver's minute mark is
        // second 59 of the minute before.
        let mut levels: Vec<u32> = vec![1; 20];
        for t in [first, second, summer] {
            levels.extend(dcf77::levels(t).into_iter().map(u32::from));
        }
        let mut bad = dcf77::levels(summer);
        bad[30 * 10 + 1] = !bad[30 * 10 + 1]; // an hour bit flipped
        levels.extend(bad.into_iter().map(u32::from));
        levels.extend([1; 20]);
        // (sigrok reads the pulses, low here, as high ones.)
        let line = capture(&mut h, vec![Box::new(|chip| !out_pin(chip, 0))]);
        let runs = crate::infrared::key_line(&mut h, &parallel::pack(1, &levels), 32);
        // sigrok's DCF77 decoder (32 clocks are 100 ms).
        let got = sigrok("dcf77", &line.borrow(), 320, "dcf77:data=0", "dcf77=minute:hour:hour-parity:day:day-of-week:month:year:date-parity:warning");
        // It starts at the first minute mark, so from the second minute on;
        // the flipped bit makes hour 13 an 11 with a bad parity.
        let minute = |m: &str, h: &str, parity: &str, day: &str, weekday: &str, month: &str| {
            [m, h, parity, day, weekday, month, "Year: 27", "Date parity: OK"].map(String::from).to_vec()
        };
        let july = ("Day: 14", "Day of week: 3 (Wednesday)", "Month: 7 (July)");
        let expected = [
            minute("Minutes: 0", "Hours: 0", "Hour parity: OK", "Day: 1", "Day of week: 5 (Friday)", "Month: 1 (January)"),
            minute("Minutes: 42", "Hours: 13", "Hour parity: OK", july.0, july.1, july.2),
            minute("Minutes: 42", "Hours: 11", "Hour parity: INVALID!", july.0, july.1, july.2),
        ]
        .concat();
        assert_eq!(got, expected);
        let ms: Vec<(bool, u32)> = runs.iter().map(|&(l, c)| (l, c * 100 / 32)).collect();
        let got = dcf77::decode(&ms);
        assert_eq!(got, [Ok(first), Ok(second), Ok(summer), Err(dcf77::Error::Check)]);
        let bits = dcf77::bits(second);
        assert!(bits[20] && !bits[17] && bits[18], "start of time, CET");
    })
}
