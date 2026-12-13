//! Single-wire and pulse-coded devices: the programs of this family in
//! [docs/programs.md](../../docs/programs.md), on the whole chip.

use crate::common::*;
use std::collections::VecDeque;

/// Dallas/Maxim CRC-8 (polynomial x^8 + x^5 + x^4 + 1, reflected).
fn crc8_maxim(bytes: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &byte in bytes {
        let mut b = byte;
        for _ in 0..8 {
            let mix = (crc ^ b) & 1;
            crc >>= 1;
            if mix != 0 {
                crc ^= 0x8C;
            }
            b >>= 1;
        }
    }
    crc
}

/// Levels of (DATA, CLK) for frames a PS/2 device sends, one pair per
/// clock: data set while CLK is high, CLK low for `half` clocks.
fn ps2_wave(frames: &[[bool; 11]], half: usize) -> Vec<(bool, bool)> {
    let mut wave = vec![(true, true); 4 * half];
    for frame in frames {
        for &bit in frame {
            wave.extend(std::iter::repeat_n((bit, true), half / 2));
            wave.extend(std::iter::repeat_n((bit, false), half));
            wave.extend(std::iter::repeat_n((bit, true), half / 2));
        }
        wave.extend(std::iter::repeat_n((true, true), 4 * half));
    }
    wave
}

fn ps2_frame(byte: u8, good_parity: bool) -> [bool; 11] {
    let mut frame = [false; 11];
    for i in 0..8 {
        frame[1 + i] = byte >> i & 1 == 1;
    }
    frame[9] = byte.count_ones().is_multiple_of(2) == good_parity;
    frame[10] = true;
    frame
}

/// A DHT22 on GPIO 0: answers a start pulse of at least `min_low` clocks
/// with its response and 40 bits, `us` clocks per microsecond.
fn dht_sensor(bytes: [u8; 5], us: u64, min_low: u64) -> impl FnMut(&mut Chip<'_>, u64) {
    let bits: Vec<bool> = bytes.iter().flat_map(|&b| (0..8).rev().map(move |i| b >> i & 1 == 1)).collect();
    // Levels the sensor drives (true = pulls low) from its start, in us.
    let mut script: Vec<(bool, u64)> = vec![(false, 30), (true, 80), (false, 80)];
    for &b in &bits {
        script.push((true, 50));
        script.push((false, if b { 70 } else { 27 }));
    }
    script.push((true, 50));
    let mut low_since: Option<u64> = None;
    let mut started: Option<u64> = None;
    move |chip, cycle| {
        let host_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
        if host_low {
            low_since.get_or_insert(cycle);
        } else if let Some(t) = low_since.take()
            && cycle - t >= min_low
        {
            started = Some(cycle);
        }
        let mut sensor_low = false;
        if let Some(s) = started {
            let mut at = (cycle - s) / us;
            for &(low, len) in &script {
                if at < len {
                    sensor_low = low;
                    break;
                }
                at -= len;
            }
        }
        chip.uio_in = (chip.uio_in & !1) | u8::from(!(host_low || sensor_low));
    }
}

/// Manchester bits of a DALI line (1 = low then high), `half` clocks a half
/// bit, after each falling edge from idle: the frames of `bits` bits.
fn dali_frames(samples: &[bool], half: usize, bits: usize) -> Vec<u32> {
    let mut frames = Vec::new();
    let mut i = 1;
    while i < samples.len() {
        if samples[i - 1] && !samples[i] {
            let at = |n: usize| samples.get(i + n).copied().unwrap_or(true);
            // Start bit: low then high.
            assert!(!at(half / 2) && at(half + half / 2), "start bit at {i}");
            let mut v = 0u32;
            for b in 1..=bits {
                let (first, second) = (at(2 * b * half + half / 2), at(2 * b * half + half + half / 2));
                assert_ne!(first, second, "bit {b} of the frame at {i} is bi-phase");
                v = v << 1 | u32::from(second);
            }
            // Two stop bits of idle line.
            assert!((0..4 * half).all(|n| at(2 * (bits + 1) * half + n)), "stop bits at {i}");
            frames.push(v);
            i += 2 * (bits + 1) * half;
        } else {
            i += 1;
        }
    }
    frames
}

#[test]
fn ws2812_pixels() -> TestResult {
    use ferisc::programs::ws2812;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = ws2812::tx(3, 4, 3);
    h.load(&program);
    // 8 clocks per step: a bit is 80 clocks, high for 24 (0) or 56 (1).
    h.configure(
        0,
        &program,
        SmSetup {
            clkdiv: 7,
            pins: Pins {
                side_base: 8,
                ..Pins::default()
            },
        },
    );
    let line = record(&mut h, |chip| chip.uo_out & 1 == 1);
    h.enable(1);
    let colours = [(0xFF, 0x00, 0x80), (0x12, 0x34, 0x56), (0x00, 0x00, 0x00)];
    for &(r, g, b) in &colours {
        h.write(reg::txf(0), ws2812::rgb(r, g, b));
    }
    h.ticks(3 * 24 * 80 + 2000);
    let expected: Vec<bool> = colours
        .iter()
        .flat_map(|&(r, g, b)| msb_first(u32::from(g) << 16 | u32::from(r) << 8 | u32::from(b), 24))
        .collect();

    let samples = line.borrow();
    let first = samples.iter().position(|&s| s).expect("a first pulse");
    let pulses = runs(&samples[first..]);
    let mut bits = Vec::new();
    for (index, pair) in pulses.chunks(2).enumerate() {
        let (high, len) = pair[0];
        assert!(high);
        bits.push(match len {
            24 => false,
            56 => true,
            other => panic!("pulse {index}: {other} clocks high"),
        });
        if index + 1 < expected.len() {
            assert_eq!(len + pair[1].1, 80, "bit {index}: 80 clocks");
        } else {
            assert!(
                pair.len() == 1 || pair[1].1 > 1000,
                "the line rests low after the last bit"
            );
        }
    }
    assert_eq!(bits, expected);
    Ok(())
}

#[test]
fn onewire_read_rom() -> TestResult {
    use ferisc::programs::onewire;
    const US: u64 = 60; // clocks per microsecond
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let mut rom = vec![0x28, 0xFF, 0x4C, 0x8A, 0x10, 0x16, 0x03];
    rom.push(crc8_maxim(&rom));
    let rom_bits = lsb_first(&rom);

    // A device on GPIO 4: presence pulse after a reset, then READ ROM.
    #[derive(Debug)]
    enum State {
        Idle,
        Command(u8, u8),
        Rom(usize),
    }
    let present = Rc::new(RefCell::new(true));
    let pulses = Rc::new(RefCell::new(Vec::<u64>::new()));
    let (here, lows) = (present.clone(), pulses.clone());
    let (mut state, mut fell, mut was_low) = (State::Idle, 0u64, false);
    let (mut hold_until, mut presence) = (0u64, (0u64, 0u64));
    h.external = Some(Box::new(move |chip, cycle| {
        assert_eq!(
            chip.uio_out & chip.uio_oe & 1 << 4,
            0,
            "the bus driven high"
        );
        let low = chip.uio_oe & 1 << 4 != 0;
        if low && !was_low {
            fell = cycle;
            if let State::Rom(i) = state
                && !rom_bits[i]
            {
                hold_until = cycle + 30 * US;
            }
        } else if !low && was_low {
            let width = cycle - fell;
            lows.borrow_mut().push(width);
            if width >= 480 * US {
                if *here.borrow() {
                    presence = (cycle + 30 * US, cycle + 150 * US);
                    state = State::Command(0, 0);
                }
            } else {
                state = match state {
                    State::Command(n, value) => {
                        let value = value >> 1 | u8::from(width < 15 * US) << 7;
                        match n + 1 {
                            8 if value == 0x33 => State::Rom(0),
                            8 => State::Idle,
                            n => State::Command(n, value),
                        }
                    }
                    State::Rom(i) if i + 1 < rom_bits.len() => State::Rom(i + 1),
                    _ => State::Idle,
                };
            }
        }
        was_low = low;
        let device_low = cycle < hold_until || (presence.0..presence.1).contains(&cycle);
        let bus = !(low || device_low);
        chip.uio_in = (chip.uio_in & !(1 << 4)) | u8::from(bus) << 4;
    }));

    let program = onewire::controller();
    h.load(&program);
    h.configure(
        1,
        &program,
        SmSetup {
            clkdiv: 59,
            pins: Pins {
                set_base: 4,
                out_base: 4,
                in_base: 4,
                ..Pins::default()
            },
        },
    );
    h.exec(1, instr!(set(pins, 0)));
    h.exec(1, instr!(set(pindirs, 0)));
    h.enable(0b10);

    queue(&mut h, 1, onewire::reset());
    queue(&mut h, 1, onewire::byte(0x33));
    let mut replies = vec![receive(&mut h, 1), receive(&mut h, 1)];
    for _ in 0..8 {
        queue(&mut h, 1, onewire::byte(0xFF));
        replies.push(receive(&mut h, 1));
    }
    assert_eq!(replies[0], 0, "presence pulse");
    assert_eq!(replies[1], 0x33, "the command reads back");
    let got: Vec<u8> = replies[2..].iter().map(|&w| w as u8).collect();
    assert_eq!(got, rom);
    assert_eq!(crc8_maxim(&got), 0, "the ROM passes its CRC");

    // Slot timing as the master drives it: reset, then write-0 and write-1
    // slots.
    let lows = pulses.borrow().clone();
    assert!(
        (480 * US..=520 * US).contains(&lows[0]),
        "reset pulse of {} us",
        lows[0] / US
    );
    for (i, &width) in lows[1..].iter().enumerate() {
        let us = width as f64 / US as f64;
        assert!(
            (5.0..=7.0).contains(&us) || (60.0..=62.0).contains(&us),
            "slot {i}: low for {us} us"
        );
    }

    // Nobody on the bus: no presence pulse.
    *present.borrow_mut() = false;
    queue(&mut h, 1, onewire::reset());
    assert_eq!(receive(&mut h, 1), 1, "no presence pulse");
    Ok(())
}

#[test]
fn ps2_keyboard_frames() -> TestResult {
    use ferisc::programs::ps2;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = ps2::rx();
    h.load(&program);
    // A step of 4 us at 60 MHz.
    h.configure(
        2,
        &program,
        SmSetup {
            clkdiv: 239,
            pins: Pins {
                in_base: 8,
                ..Pins::default()
            },
        },
    );
    // 'A' pressed and released, then a frame with a parity error. A CLK
    // half period of 2400 clocks: 12.5 kHz at 60 MHz.
    let codes = [0x1C, 0xF0, 0x1C];
    let mut frames: Vec<[bool; 11]> = codes.iter().map(|&c| ps2_frame(c, true)).collect();
    frames.push(ps2_frame(0x5A, false));
    let mut wave = ps2_wave(&frames, 2400);
    // A frame the device gives up after five bits, CLK back high; one the
    // host stops by holding CLK low in its seventh bit; then a whole one.
    let whole = ps2_wave(&[ps2_frame(0x2D, true)], 2400);
    let bit = |n: usize| 4 * 2400 + n * 2 * 2400;
    wave.extend(&whole[..bit(5)]);
    wave.extend(vec![(true, true); 4 * 2400]);
    wave.extend(&whole[..bit(6) + 2400]);
    wave.extend(vec![(true, false); 8 * 2400]);
    wave.extend(&whole);
    let length = wave.len() as u64;
    let start = h.cycle;
    h.external = Some(Box::new(move |chip, cycle| {
        let (data, clk) = wave[((cycle - start).min(length - 1)) as usize];
        chip.ui_in = (chip.ui_in & !0b1_1000) | u8::from(data) << 3 | u8::from(clk) << 4;
    }));
    let lines = capture(&mut h, vec![input(1), input(0)]);
    h.enable(0b100);
    h.ticks(length as usize + 100);
    let words: Vec<u32> = (0..4).map(|_| h.read(reg::rxf(2))).collect();
    // sigrok reads the same frames from the same lines, and the same
    // parity error. It has no notion of a frame cut short, so it takes the
    // two cut short (and the gap after them) for one frame with a bad
    // parity, which the receiver drops.
    let got = sigrok("ps2_rx", &lines.borrow(), 60_000_000, "ps2:clk=0:data=1", "ps2=word:parity-err");
    let expected = [
        "Data: 1c", "Data: f0", "Data: 1c", "Data: 5a", "Parity error",
        "Data: ad", "Parity error", "Data: 2d",
    ];
    assert_eq!(got, expected);
    let decoded: Vec<_> = words.iter().map(|&w| ps2::decode(w)).collect();
    assert_eq!(
        decoded,
        [Ok(0x1C), Ok(0xF0), Ok(0x1C), Err(ps2::FrameError::Parity)]
    );
    assert_eq!(
        ps2::decode(h.read(reg::rxf(2))),
        Ok(0x2D),
        "the frame after the two cut short"
    );
    assert_eq!(h.read(reg::FSTAT) >> 10 & 1, 1, "five frames, five words");
    Ok(())
}

#[test]
fn ws2812_exact_800_khz() -> TestResult {
    // (3, 4, 3) steps of 7.5 clocks: every bit exactly 75 clocks (1.25 us).
    use ferisc::programs::ws2812;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = ws2812::tx(3, 4, 3);
    h.load(&program);
    let pins = Pins {
        side_base: 8,
        ..Pins::default()
    };
    h.configure_at(0, &program, 8_000_000, pins);
    assert_eq!(h.read(reg::clkdiv(0)), 0x0080_0006);
    let line = record(&mut h, |chip| chip.uo_out & 1 == 1);
    h.enable(1);
    let colours = [(0xFF, 0x00, 0x80), (0x12, 0x34, 0x56)];
    for &(r, g, b) in &colours {
        h.write(reg::txf(0), ws2812::rgb(r, g, b));
    }
    h.ticks(2 * 24 * 75 + 2000);
    let expected: Vec<bool> = colours
        .iter()
        .flat_map(|&(r, g, b)| msb_first(u32::from(g) << 16 | u32::from(r) << 8 | u32::from(b), 24))
        .collect();
    let samples = line.borrow();
    let first = samples.iter().position(|&s| s).expect("a first pulse");
    let pulses = runs(&samples[first..]);
    let mut bits = Vec::new();
    for (index, pair) in pulses.chunks(2).enumerate().take(expected.len()) {
        let (high, len) = pair[0];
        assert!(high);
        bits.push(match len {
            22 | 23 => false,
            52 | 53 => true,
            other => panic!("pulse {index}: {other} clocks high"),
        });
        if index + 1 < expected.len() {
            assert_eq!(len + pair[1].1, 75, "bit {index}: 75 clocks");
        }
    }
    assert_eq!(bits, expected);
    Ok(())
}

#[test]
fn wiegand_frames() -> TestResult {
    use programs::wiegand;
    let frames = [wiegand::h10301(42, 12345), wiegand::h10301(255, 0), wiegand::h10301(1, 0xFFFF)];
    assert_eq!(wiegand::h10301(42, 12345) >> 1 & 0xFF_FFFF, 42 << 16 | 12345);
    let tx = wiegand::tx(26, 5, 0);
    let rx = wiegand::rx(26);
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        h.configure(0, &tx, SmSetup { clkdiv: 3, pins: Pins { set_base: 8, ..Pins::default() } });
        h.configure(1, &rx, SmSetup { clkdiv: 0, pins: Pins { in_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 3)));
        // The bus: D0 = GPIO 8, D1 = GPIO 9, looped back to the inputs; a
        // reader of the wire records each pulse.
        let pulses = Rc::new(RefCell::new(Vec::new()));
        let sink = pulses.clone();
        let mut last = (true, true);
        h.external = Some(Box::new(move |chip, _| {
            let d = (out_pin(chip, 0), out_pin(chip, 1));
            drive(chip, 0, d.0);
            drive(chip, 1, d.1);
            if last == (true, true) && d != last {
                assert!(d.0 != d.1, "one line at a time");
                sink.borrow_mut().push(!d.1);
            }
            last = d;
        }));
        let wire = capture(&mut h, vec![output(0), output(1)]);
        for f in frames {
            h.write(reg::txf(0), f << 6);
        }
        h.enable(0b11);
        h.ticks(3 * 26 * 200 + 500);
        let bits: Vec<bool> = frames.iter().flat_map(|&f| (0..26).rev().map(move |i| f >> i & 1 == 1)).collect();
        assert_eq!(*pulses.borrow(), bits, "pulses on the wire");
        assert_eq!(read_words(&mut h, 1, 3), frames, "frames received");
        // The receiver and sigrok's Wiegand decoder read the same bits.
        let got = sigrok("wiegand_rx", &wire.borrow(), 136_000, "wiegand:d0=0:d1=1:bitwidth_ms=1", "wiegand=bit");
        let expected: Vec<String> = bits.iter().map(|&b| u8::from(b).to_string()).collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn dht22_reading() -> TestResult {
    use programs::dht;
    // 65.3 % and -10.1 degrees.
    let bytes = [0x02, 0x8D, 0x80, 0x65, 0x02u8.wrapping_add(0x8D).wrapping_add(0x80).wrapping_add(0x65)];
    let program = dht::read(1);
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 0, in_base: 0, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 59, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        h.external = Some(Box::new(dht_sensor(bytes, 60, 60 * 900)));
        let lines = capture(&mut h, vec![line(0)]);
        h.enable(1);
        h.write(reg::txf(0), 0);
        h.ticks(60 * (1100 + 200 + 40 * 130 + 200));
        // The whole exchange (start, response, 40 bits) as sigrok reads it.
        let got = sigrok("dht22", &lines.borrow(), 60_000_000, "am230x:sda=0", "am230x=start:response:humidity:temperature:checksum:end");
        let expected = ["Start", "Response", "Humidity: 65.3 %", "Temperature: -10.1 °C", "Checksum: OK", "End"];
        assert_eq!(got, expected);
        let words = read_words(&mut h, 0, 2);
        let got = dht::decode([words[0], words[1]]).expect("checksum");
        assert_eq!(got, bytes);
        assert_eq!(dht::dht22_temperature(got), -101);
        assert_eq!(u16::from(got[0]) << 8 | u16::from(got[1]), 653);
        assert_eq!(dht::decode([words[0] ^ 1, words[1]]), None, "a bad checksum");
    })
}

#[test]
fn dcc_packets() -> TestResult {
    use programs::dcc;
    // Locomotive 3, speed step forward 6; then an idle packet.
    let bits = [dcc::packet(&[0x03, 0x66]), dcc::packet(&[0xFF, 0x00])].concat();
    let words = dcc::pack(&bits);
    let program = dcc::tx();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = lines.clone();
        h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push((out_pin(chip, 0), out_pin(chip, 1)))));
        for &w in &words {
            h.write(reg::txf(0), w);
        }
        h.enable(1);
        h.ticks(words.len() * 32 * 100 + 200);
        let l = lines.borrow();
        let first = l.iter().position(|&(a, _)| a).unwrap();
        assert!(l[first..].iter().all(|&(a, b)| a != b), "the two outputs are opposite");
        // Half periods: 29 for a 1, 50 for a 0; two per bit.
        let halves: Vec<usize> = runs(&l[first..].iter().map(|x| x.0).collect::<Vec<_>>()).iter().map(|r| r.1).collect();
        let mut got = Vec::new();
        for pair in halves.chunks(2).take(bits.len()) {
            assert_eq!(pair[0], pair[1], "both halves of a bit");
            got.push(match pair[0] {
                29 => true,
                50 => false,
                other => panic!("half bit of {other} steps"),
            });
        }
        assert_eq!(got, bits);
        assert_eq!(&bits[..15], &[true, true, true, true, true, true, true, true, true, true, true, true, true, true, false]);
    })
}

#[test]
fn sent_frames() -> TestResult {
    use programs::sent;
    let frames = [[0u8, 1, 2, 3, 4, 5, 6, 7], [3, 15, 0, 15, 0, 9, 12, 5]];
    let program = sent::tx();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = record(&mut h, |chip| out_pin(chip, 0));
        for f in frames {
            h.write(reg::txf(0), sent::frame(f));
        }
        h.enable(1);
        h.ticks(2 * (56 + 8 * 27) + 200);
        let l = line.borrow();
        let falls: Vec<usize> = (1..l.len()).filter(|&i| l[i - 1] && !l[i]).collect();
        let periods: Vec<usize> = falls.windows(2).map(|w| w[1] - w[0]).collect();
        let lows: Vec<usize> = runs(&l[falls[0]..]).iter().filter(|r| !r.0).map(|r| r.1).collect();
        assert!(lows.iter().all(|&n| n == 5), "low for 5 ticks: {lows:?}");
        let mut expected = Vec::new();
        for f in frames {
            expected.push(56);
            expected.extend(f.iter().map(|&n| 12 + usize::from(n)));
        }
        // The last nibble ends with the next synchronisation pulse, which
        // then waits for a frame.
        assert_eq!(periods, expected);
        assert!(l[l.len() - 1], "resting high");
    })
}

#[test]
fn dali_forward_and_backward_frames() -> TestResult {
    use programs::dali;
    // Forward frames (16 bits) from SM0 to SM1 on GPIO 8, backward frames
    // (8 bits) from SM2 to SM3 on GPIO 9; half bits of 8 steps at CLKDIV 1.
    let forward = [
        dali::forward(dali::short_address(5, true), 254),
        dali::forward(dali::group_address(3, false), 0x05),
        dali::forward(dali::broadcast(false), 0x00),
        dali::forward(0xA5, 0x5A),
    ];
    let backward = [0xFFu32 << 24, 0x00, 0x96 << 24];
    with_chip(|mut h| {
        let (tx16, rx16, tx8, rx8) = (dali::tx(8, 16), dali::rx(8, 16), dali::tx(8, 8), dali::rx(8, 8));
        h.load_into(0b0001, &tx16);
        h.load_into(0b0010, &rx16);
        h.load_into(0b0100, &tx8);
        h.load_into(0b1000, &rx8);
        for (sm, p, pin) in [(0, &tx16, 8), (1, &rx16, 8), (2, &tx8, 9), (3, &rx8, 9)] {
            let pins = Pins { out_base: pin, set_base: pin, in_base: pin, ..Pins::default() };
            h.configure(sm, p, SmSetup { clkdiv: 1, pins });
        }
        h.exec(0, instr!(set(pins, 1)));
        h.exec(2, instr!(set(pins, 1)));
        h.external = Some(Box::new(|chip, _| {
            let (a, b) = (out_pin(chip, 0), out_pin(chip, 1));
            drive(chip, 0, a);
            drive(chip, 1, b);
        }));
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = lines.clone();
        h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push((out_pin(chip, 0), out_pin(chip, 1)))));
        let wire = capture(&mut h, vec![output(0)]);
        h.enable(0b1111);
        h.ticks(50);
        for &w in &forward {
            h.write(reg::txf(0), w);
        }
        for &w in &backward {
            h.write(reg::txf(2), w);
        }
        h.ticks(4 * 2 * 16 * 19 + 400);
        let l = lines.borrow().clone();
        let a: Vec<bool> = l.iter().map(|x| x.0).collect();
        let b: Vec<bool> = l.iter().map(|x| x.1).collect();
        let expected16: Vec<u32> = forward.iter().map(|w| w >> 16).collect();
        let expected8: Vec<u32> = backward.iter().map(|w| w >> 24).collect();
        assert_eq!(dali_frames(&a, 16, 16), expected16, "forward frames on the wire");
        assert_eq!(dali_frames(&b, 16, 8), expected8, "backward frames on the wire");
        assert_eq!(read_words(&mut h, 1, 4), expected16, "forward frames received");
        assert_eq!(read_words(&mut h, 3, 3), expected8, "backward frames received");
        assert_eq!(expected16[0], 0x0AFE, "DAPC 254 to short address 5");
        assert_eq!(expected16[1], 0x8705, "RECALL MAX LEVEL (command 5) to group 3");
        // The forward frames that SM1 received, as sigrok's DALI decoder
        // reads them (half bits of 16 clocks: 1200 baud).
        let got = sigrok("dali_rx", &wire.borrow(), 38_400, "dali:dali=0", "dali=raw");
        let raw: Vec<String> = expected16
            .iter()
            .flat_map(|w| ["Startbit: 1".to_string(), format!("Raw data: {:02X}", w >> 8), format!("Raw data: {:02X}", w & 0xFF)])
            .collect();
        assert_eq!(got, raw);
    })
}

#[test]
fn dshot_frames() -> TestResult {
    use programs::dshot;
    let program = dshot::tx();
    let frames = [dshot::frame(48, false), dshot::frame(1046, true), dshot::frame(2047, false)];
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, ..Pins::default() } });
        let line = record(&mut h, |chip| out_pin(chip, 0));
        h.enable(1);
        for f in frames {
            h.write(reg::txf(0), f);
            h.ticks(16 * 8 + 60);
        }
        // Each bit: 8 steps, high for 3 (0) or 6 (1).
        let r = runs(&line.borrow());
        let highs: Vec<usize> = r.iter().filter(|x| x.0).map(|x| x.1).collect();
        assert!(highs.iter().all(|&n| n == 3 || n == 6), "{highs:?}");
        let bits: Vec<bool> = highs.iter().map(|&n| n == 6).collect();
        let got: Vec<u32> = bits.chunks(16).map(|c| c.iter().fold(0u32, |v, &b| v << 1 | u32::from(b)) << 16).collect();
        assert_eq!(got, frames);
        // Inside a frame, bits follow each other every 8 steps.
        let periods: Vec<usize> = r.windows(2).filter(|w| w[0].0 && w[1].1 < 8).map(|w| w[0].1 + w[1].1).collect();
        assert!(periods.iter().all(|&n| n == 8), "{periods:?}");
        // The usual example: throttle 1046 without telemetry, checksum 6.
        assert_eq!(dshot::frame(1046, false) >> 16, 1046 << 5 | 6);
        assert_eq!(dshot::step_hz(600), 4_800_000);
    })
}

#[test]
fn ps2_host_to_device() -> TestResult {
    use programs::ps2;
    // DATA GPIO 0, CLK GPIO 1, open drain. A keyboard model: sees CLK held
    // low, then DATA low after CLK is released, and clocks 10 bits in (data
    // read while CLK is high) and gives its ACK. Steps of 4 clocks; the
    // keyboard's clock period is 160 clocks.
    let program = ps2::host_tx();
    let received = Rc::new(RefCell::new(Vec::new()));
    let sink = received.clone();
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 0, out_base: 0, in_base: 0, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 3, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let mut clk_low_since: Option<u64> = None;
        let mut requested = false;
        let mut started: Option<u64> = None;
        let mut bits = Vec::new();
        h.external = Some(Box::new(move |chip, cycle| {
            let driven = |n: u8| chip.uio_oe >> n & 1 == 1 && chip.uio_out >> n & 1 == 0;
            let (host_data, host_clk) = (driven(0), driven(1));
            if host_clk {
                clk_low_since.get_or_insert(cycle);
            } else if let Some(t) = clk_low_since.take() {
                requested = cycle - t >= 100;
            }
            if requested && !host_clk && host_data && started.is_none() {
                started = Some(cycle);
                bits.clear();
            }
            // 11 clock pulses: low 80 clocks, then high 80; the bits are read
            // in the middle of the high half, the ACK driven in pulse 11.
            let (mut dev_clk_low, mut dev_data_low) = (false, false);
            if let Some(s) = started {
                let t = cycle - s;
                let n = (t / 160) as usize;
                let phase = t % 160;
                if n < 11 {
                    dev_clk_low = phase < 80;
                    if phase == 120 && n < 10 {
                        bits.push(!host_data);
                    }
                    dev_data_low = n == 10;
                } else {
                    started = None;
                    requested = false;
                    sink.borrow_mut().push(bits.clone());
                }
            }
            let data = !(host_data || dev_data_low);
            let clk = !(host_clk || dev_clk_low);
            chip.uio_in = (chip.uio_in & !3) | u8::from(data) | u8::from(clk) << 1;
        }));
        h.enable(1);
        for b in [0xEDu8, 0x02] {
            h.write(reg::txf(0), ps2::command(b));
            h.ticks(160 * 4 + 12 * 160 + 400);
        }
        let frames = received.borrow().clone();
        assert_eq!(frames.len(), 2);
        for (bits, b) in frames.iter().zip([0xEDu8, 0x02]) {
            let byte = bits[..8].iter().rev().fold(0u8, |v, &x| v << 1 | u8::from(x));
            assert_eq!(byte, b);
            let ones = bits[..9].iter().filter(|&&x| x).count();
            assert_eq!(ones % 2, 1, "odd parity");
            assert!(bits[9], "stop bit");
        }
        assert_eq!(read_words(&mut h, 0, 2), [0, 0], "acknowledged");
    })
}

#[test]
fn cec_messages() -> TestResult {
    use programs::cec;
    // The CEC line on GPIO 0 (open drain), steps of 4 clocks instead of
    // 50 us. A follower at logical address 0 (the TV) reads each bit 21
    // steps after its falling edge and acknowledges the blocks sent to it
    // by holding the ACK bit low to 30 steps.
    const STEP: u64 = 4;
    let program = cec::initiator();
    let seen = Rc::new(RefCell::new(Vec::<Vec<u8>>::new()));
    let sink = seen.clone();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { set_base: 0, out_base: 0, in_base: 0, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let (mut line, mut fell, mut bit) = (true, None::<u64>, 0usize);
        let (mut byte, mut eom, mut ours, mut started) = (0u8, false, false, false);
        let mut message: Vec<u8> = Vec::new();
        let mut ack_until = 0u64;
        h.external = Some(Box::new(move |chip, cycle| {
            let initiator_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            let now = !(initiator_low || cycle < ack_until);
            if line && !now {
                fell = Some(cycle);
            }
            if !line && now && fell.is_some_and(|f| cycle - f > 60 * STEP) {
                // A start bit.
                started = true;
                bit = 0;
                byte = 0;
                message.clear();
                fell = None;
            }
            if let Some(f) = fell
                && started
                && cycle - f == 21 * STEP
            {
                let b = now;
                match bit {
                    0..=7 => byte = byte << 1 | u8::from(b),
                    8 => eom = b,
                    _ => {}
                }
                bit += 1;
                if bit == 9 {
                    message.push(byte);
                    ours = message[0] & 15 == 0;
                }
                if bit == 10 {
                    bit = 0;
                    byte = 0;
                    if eom {
                        sink.borrow_mut().push(message.clone());
                        started = false;
                    }
                }
            }
            // The ACK bit's falling edge: hold the line to 30 steps.
            if let Some(f) = fell
                && started
                && bit == 9
                && ours
                && cycle == f
            {
                ack_until = f + 30 * STEP;
            }
            let level = !(initiator_low || cycle < ack_until);
            line = level;
            chip.uio_in = (chip.uio_in & !1) | u8::from(level);
        }));
        h.enable(1);
        // Image View On from a player (4) to the TV (0), then a poll of
        // address 5, which nobody acknowledges.
        let mut words = cec::message(4, 0, &[0x04]);
        words.extend(cec::message(4, 5, &[]));
        for &w in &words {
            h.write(reg::txf(0), w);
        }
        h.ticks((STEP as usize) * (2 * 90 + 3 * 52 * 10) + 200);
        let got: Vec<(u8, bool, bool)> = read_words(&mut h, 0, 3).iter().map(|&w| cec::received(w)).collect();
        assert_eq!(got, [(0x40, false, true), (0x04, true, true), (0x45, true, false)]);
        assert_eq!(seen.borrow()[0], [0x40, 0x04]);
        assert_eq!(seen.borrow()[1], [0x45]);
    })
}

#[test]
fn ppm_frames_and_period() -> TestResult {
    use programs::{ppm, pulse};
    // Steps of 1 clock: channels of 100 to 200 steps, pulses of 20, a
    // frame of 1000 (1 us steps: 1 to 2 ms, 0.3 ms, 22.5 ms).
    let channels = [100, 150, 200, 120];
    let mut words = ppm::frame(&channels, 20, 1000);
    words.extend(ppm::frame(&channels, 20, 1000));
    let (tx, counter) = (ppm::tx(false), pulse::period());
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &counter);
        let pins = Pins { set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins });
        h.configure(1, &counter, SmSetup { clkdiv: 0, pins });
        h.exec(0, instr!(set(pins, 1)));
        loopback(&mut h);
        let line = record(&mut h, |chip| out_pin(chip, 0));
        feed(&mut h, 0, &words[..8], |_| {});
        h.enable(0b11);
        let mut periods = Vec::new();
        feed(&mut h, 0, &words[8..], |h| drain(h, 1, &mut periods));
        for _ in 0..12 {
            h.ticks(200);
            drain(&mut h, 1, &mut periods);
        }
        let r = runs(&line.borrow());
        // Low pulses of 20 clocks, and the times between their starts.
        let pulses: Vec<usize> = r.iter().filter(|x| !x.0).map(|x| x.1).collect();
        assert!(pulses.iter().all(|&p| p == 20), "{pulses:?}");
        let gaps: Vec<usize> = r[1..].chunks(2).map(|c| c.iter().map(|x| x.1).sum()).collect();
        assert_eq!(gaps[..9], [100, 150, 200, 120, 430, 100, 150, 200, 120]);
        // The frequency counter: the same times, rising edge to rising edge.
        let measured: Vec<usize> = periods.iter().map(|&n| 2 * n as usize + 6).collect();
        for (m, g) in measured.iter().zip(&gaps) {
            assert!(m.abs_diff(*g) <= 1, "{measured:?} vs {gaps:?}");
        }
        assert_eq!(measured.len(), 9);
    })
}

#[test]
fn sk6812_rgbw() -> TestResult {
    use programs::ws2812;
    let leds = [ws2812::rgbw(0x12, 0x34, 0x56, 0x78), ws2812::rgbw(0xFF, 0, 0x80, 1)];
    assert_eq!(leds[0], 0x3412_5678);
    let program = ws2812::tx_rgbw(3, 4, 3);
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, ..Pins::default() } });
        let line = record(&mut h, |chip| out_pin(chip, 0));
        for &w in &leds {
            h.write(reg::txf(0), w);
        }
        h.enable(1);
        h.ticks(800);
        let r = runs(&line.borrow());
        let bits: Vec<bool> = r.iter().filter(|x| x.0).map(|x| x.1 == 7).collect();
        assert!(r.iter().filter(|x| x.0).all(|x| x.1 == 3 || x.1 == 7));
        let words: Vec<u32> = bits.chunks(32).map(|c| c.iter().fold(0, |w, &b| w << 1 | u32::from(b))).collect();
        assert_eq!(words, leds);
    })
}

/// SAE J1850 VPW symbols of a frame (bytes with their CRC), in steps:
/// (level, length) from the start of frame to the last symbol.
fn vpw_symbols(bytes: &[u8], short: usize, long: usize, sof: usize) -> Vec<(bool, usize)> {
    let mut symbols = vec![(true, sof)];
    for (i, bit) in bytes_msb_first(bytes).into_iter().enumerate() {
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
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        h.configure(0, &tx, SmSetup { clkdiv: 9, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.configure(1, &rx, SmSetup { clkdiv: 9, pins: Pins { in_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0))); // passive
        loopback(&mut h);
        let line = record(&mut h, |chip| out_pin(chip, 0));
        let wire = capture(&mut h, vec![output(0)]);
        h.enable(0b11);
        let mut got = Vec::new();
        for m in messages {
            feed(&mut h, 0, &j1850::frame(m), |h| drain(h, 1, &mut got));
        }
        // A word per byte: the host reads them as they come.
        for _ in 0..30 * messages.len() {
            h.ticks(STEP * 100);
            drain(&mut h, 1, &mut got);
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
        // at a mode 0x41 answer with data: tests/sigrok.rs avoids those.)
        let s = sigrok("j1850_rx", &wire.borrow(), 2_500_000, "sae_j1850_vpw:data=0", "sae_j1850_vpw=sof:byte:ifs:warn");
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
    with_chip(|mut h| {
        h.load(&rx);
        h.configure(0, &rx, SmSetup { clkdiv: 9, pins: Pins { in_base: 8, ..Pins::default() } });
        h.enable(1);
        // The wave starts now.
        let (source, start) = (wave.clone(), h.cycle);
        h.external = Some(Box::new(move |chip, cycle| {
            let level = source.get((cycle - start) as usize).copied().unwrap_or(false);
            drive(chip, 0, level);
        }));
        let mut got = Vec::new();
        while ((h.cycle - start) as usize) < wave.len() + 1000 {
            h.ticks(2000);
            drain(&mut h, 0, &mut got);
        }
        let (first, used) = j1850::decode(&got).expect("fast frame");
        let (second, rest) = j1850::decode(&got[used..]).unwrap_or_else(|e| panic!("slow frame: {e:?} {got:x?}"));
        assert_eq!((first.as_slice(), second.as_slice()), (&message[..], &message[..]));
        assert_eq!(used + rest, got.len(), "the glitch made no frame: {got:x?}");
    })
}

#[test]
fn morse_code_keying() -> TestResult {
    use programs::morse;
    with_chip(|mut h| {
        let text = "CQ DE FERISC 73";
        let key = capture(&mut h, vec![output(0)]);
        let runs = crate::infrared::key_line(&mut h, &morse::words(text), 64);
        assert_eq!(morse::decode(&runs, 64), text);
        // sigrok's morse decoder, a 100 ms unit (64 clocks).
        let got = sigrok("morse", &key.borrow(), 640, "morse:data=0:timeunit=0.1", "morse=word");
        assert_eq!(got, ["cq", "de", "ferisc", "73"]);
        // SOS: three dots, three dashes, three dots.
        let sos: String = morse::encode("SOS").iter().map(|&on| if on { '#' } else { '_' }).collect();
        assert_eq!(sos, "#_#_#___###_###_###___#_#_#");
    })
}

/// A joybus controller (open drain on the shared line): it times the low
/// part of each of the console's bits (under 2 us: a 1), and after the
/// stop bit of a command it knows answers 2 us later with its bytes, 1 us
/// or 3 us low a bit, and a 2 us low stop bit.
struct JoybusPad {
    us: u64,
    line: bool,
    fell: u64,
    bits: Vec<bool>,
    commands: Vec<u32>,
    /// Levels to drive (true: low) until a clock.
    schedule: VecDeque<(bool, u64)>,
}

impl JoybusPad {
    fn answer(command: u32) -> Vec<u8> {
        match command {
            0x00 => vec![0x05, 0x00, 0x02],
            0x01 => vec![0x80, 0x10, 0x7F, 0x81],
            0x40_0300 => vec![0x01, 0x80, 0x80, 0x80, 0x7F, 0x7F, 0x10, 0x20],
            other => panic!("unexpected command {other:x}"),
        }
    }

    /// One clock: the console's level (false: it pulls low); returns true
    /// when the controller pulls low.
    fn clock(&mut self, cycle: u64, console_low: bool) -> bool {
        while let Some(&(_, until)) = self.schedule.front() {
            if cycle >= until {
                self.schedule.pop_front();
            } else {
                break;
            }
        }
        if let Some(&(low, _)) = self.schedule.front() {
            return low;
        }
        let line = !console_low;
        if !line && self.line {
            self.fell = cycle;
        }
        if line && !self.line {
            self.bits.push(cycle - self.fell < 2 * self.us);
            let first = self.bits.iter().take(8).fold(0u32, |v, &b| v << 1 | u32::from(b));
            let len = if self.bits.len() >= 8 && first == 0x40 { 24 } else { 8 };
            if self.bits.len() == len + 1 {
                assert!(self.bits[len], "stop bit");
                let command = self.bits[..len].iter().fold(0u32, |v, &b| v << 1 | u32::from(b));
                self.commands.push(command);
                self.bits.clear();
                let mut t = cycle + 2 * self.us;
                for byte in Self::answer(command) {
                    for i in (0..8).rev() {
                        let low = if byte >> i & 1 == 1 { 1 } else { 3 };
                        self.schedule.push_back((false, t));
                        t += low * self.us;
                        self.schedule.push_back((true, t));
                        t += (4 - low) * self.us;
                    }
                }
                self.schedule.push_back((false, t));
                self.schedule.push_back((true, t + 2 * self.us));
                self.schedule.push_back((false, t + 3 * self.us));
            }
        }
        self.line = line;
        false
    }
}

#[test]
fn n64_and_gamecube_controllers() -> TestResult {
    use programs::joybus;
    // The line on GPIO 0; steps of 0.5 us (CLKDIV 29): a us is 60 clocks.
    let program = joybus::host();
    let pad = Rc::new(RefCell::new(JoybusPad { us: 60, line: true, fell: 0, bits: Vec::new(), commands: Vec::new(), schedule: VecDeque::new() }));
    let model = pad.clone();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 29, pins: Pins { out_base: 0, set_base: 0, in_base: 0, ..Pins::default() } });
        h.external = Some(Box::new(move |chip, cycle| {
            let console_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            let pad_low = model.borrow_mut().clock(cycle, console_low);
            chip.uio_in = (chip.uio_in & !1) | u8::from(!(console_low || pad_low));
        }));
        h.enable(0b01);
        for (command, bits, bytes) in [joybus::N64_INFO, joybus::N64_STATE, joybus::GAMECUBE_POLL] {
            for w in joybus::command(command, bits, bytes) {
                h.write(reg::txf(0), w);
            }
            let answer: Vec<u8> = (0..bytes).map(|_| receive(&mut h, 0) as u8).collect();
            assert_eq!(answer, JoybusPad::answer(command), "answer to {command:x}");
        }
        assert_eq!(pad.borrow().commands, [0x00, 0x01, 0x40_0300]);
    })
}
