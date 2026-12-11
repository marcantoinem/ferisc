//! The third set of protocol programs of `ferisc::programs`, run on the
//! whole chip against models of the devices they talk to.
//!
//! GPIO 8 and up are `uo_out` bits 0 and up as outputs and `ui_in` bits 3
//! and up as inputs; GPIO 0 to 7 are `uio`.

use ferisc::config::Pins;
use ferisc::{instr, programs};
use ferisc_test::Chip;
use ferisc_test::harness::{Harness, SmSetup, reg};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn with_chip(f: impl FnOnce(Harness<'_>)) -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    f(Harness::new(chip));
    Ok(())
}

/// Records `bit` of the outputs after every rising edge.
fn record(h: &mut Harness<'_>, bit: impl Fn(&Chip<'_>) -> bool + 'static) -> Rc<RefCell<Vec<bool>>> {
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push(bit(chip))));
    samples
}

/// Runs of equal levels: (level, length in clocks).
fn runs(samples: &[bool]) -> Vec<(bool, usize)> {
    let mut runs: Vec<(bool, usize)> = Vec::new();
    for &s in samples {
        match runs.last_mut() {
            Some((level, n)) if *level == s => *n += 1,
            _ => runs.push((s, 1)),
        }
    }
    runs
}

/// Sets input GPIO `8 + n` (`ui_in` bit `3 + n`).
fn drive(chip: &mut Chip<'_>, n: u8, level: bool) {
    let bit = 1 << (3 + n);
    chip.ui_in = if level { chip.ui_in | bit } else { chip.ui_in & !bit };
}

fn out_pin(chip: &Chip<'_>, n: u8) -> bool {
    chip.uo_out >> n & 1 == 1
}

/// Queues `words` on TX FIFO `sm`, waiting while it is full; `idle` runs
/// after each word and on every wait (to drain an RX FIFO, for example).
fn feed(h: &mut Harness<'_>, sm: u8, words: &[u32], mut idle: impl FnMut(&mut Harness<'_>)) {
    for &w in words {
        while h.read(reg::FSTAT) >> (16 + sm) & 1 == 1 {
            h.ticks(20);
            idle(h);
        }
        h.write(reg::txf(sm), w);
        idle(h);
    }
}

/// Reads `n` words from an RX FIFO.
fn read_words(h: &mut Harness<'_>, sm: u8, n: usize) -> Vec<u32> {
    (0..n).map(|_| h.read(reg::rxf(sm))).collect()
}

/// Bits of a UART line sampled at the middle of each bit, `bit` clocks per
/// bit: (data bits value, stop bits all high) per frame.
fn uart_frames(samples: &[bool], bit: usize, data_bits: usize, stop_bits: usize) -> Vec<(u32, bool)> {
    let mut frames = Vec::new();
    let mut i = 1;
    while i < samples.len() {
        if samples[i - 1] && !samples[i] {
            let at = |n: usize| samples.get(i + n * bit + bit / 2).copied().unwrap_or(true);
            let value = (0..data_bits).fold(0u32, |v, n| v | u32::from(at(1 + n)) << n);
            let stop = (0..stop_bits).all(|n| at(1 + data_bits + n));
            frames.push((value, stop));
            i += (1 + data_bits + stop_bits) * bit - bit / 2;
        } else {
            i += 1;
        }
    }
    frames
}

/// Reads every word of RX FIFO `sm` into `into`.
fn drain(h: &mut Harness<'_>, sm: u8, into: &mut Vec<u32>) {
    while h.read(reg::FSTAT) >> (8 + sm) & 1 == 0 {
        into.push(h.read(reg::rxf(sm)));
    }
}

/// Loops output GPIO 8 back to input GPIO 8.
fn loopback(h: &mut Harness<'_>) {
    h.external = Some(Box::new(|chip, _| {
        let level = out_pin(chip, 0);
        drive(chip, 0, level);
    }));
}

#[test]
fn dmx512_receiver() -> TestResult {
    use programs::dmx512;
    // Steps of 2 clocks instead of 1 us; two packets of 4 slots.
    let (tx, rx) = (dmx512::tx(), dmx512::rx());
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        loopback(&mut h);
        h.enable(0b11);
        let packets = [[0u32, 255, 128, 1], [0x17, 0, 0x55, 0xAA]];
        let mut got = Vec::new();
        for p in &packets {
            let words: Vec<u32> = std::iter::once(3).chain(p.iter().copied()).collect();
            feed(&mut h, 0, &words, |h| drain(h, 1, &mut got));
            for _ in 0..6 {
                h.ticks(150);
                drain(&mut h, 1, &mut got);
            }
        }
        let expected: Vec<u32> = packets
            .iter()
            .flat_map(|p| std::iter::once(dmx512::BREAK).chain(p.iter().map(|&s| s << 24)))
            .collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn modbus_rtu_frames() -> TestResult {
    use programs::{modbus, rs485, uart};
    // 8E1 over RS-485 from SM0, received by SM1 (looped back).
    let (tx, rx) = (rs485::tx(8, 9), uart::rx_frame(8, 9, 4));
    let request = modbus::read_holding_registers(1, 0, 10);
    assert_eq!(request, [0x01, 0x03, 0x00, 0x00, 0x00, 0x0A, 0xC5, 0xCD], "the specification's example");
    let response = modbus::frame(&[0x01, 0x03, 0x04, 0x02, 0x2B, 0x00, 0x64]);
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, side_base: 9, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        loopback(&mut h);
        h.enable(0b11);
        let mut got = Vec::new();
        for f in [&request, &response] {
            feed(&mut h, 0, &modbus::words(f), |h| drain(h, 1, &mut got));
            for _ in 0..8 {
                h.ticks(200);
                drain(&mut h, 1, &mut got);
            }
        }
        let bytes: Vec<u8> = got
            .iter()
            .map(|&w| uart::check_parity(w >> 23, 8, uart::Parity::Even).expect("parity") as u8)
            .collect();
        let (req, resp) = bytes.split_at(request.len());
        assert_eq!(modbus::check(req), Some(&request[..6]));
        assert_eq!(modbus::registers(resp), Some(vec![0x022B, 0x0064]));
        let mut bad = resp.to_vec();
        bad[4] ^= 1;
        assert_eq!(modbus::registers(&bad), None, "a corrupted frame");
        assert_eq!(modbus::write_single_register(0x11, 1, 3)[6..], modbus::crc16(&[0x11, 6, 0, 1, 0, 3]).to_le_bytes());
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
fn biss_c_encoder() -> TestResult {
    use programs::biss;
    // An 18-bit encoder: SLO acknowledges (low) at the second rising edge
    // of MA, stays low for 3 more, then start bit, CDS and the frame, one
    // bit per rising edge; then low for 100 clocks of MA high (timeout).
    let program = biss::read(27, 4);
    let frames = [
        biss::frame(0, 18, false, false),
        biss::frame(0x3_FFFF, 18, false, true),
        biss::frame(123_456, 18, true, false),
    ];
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { side_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() } });
        let list = frames;
        let (mut ma, mut rises, mut next) = (false, 0usize, 0usize);
        let (mut slo, mut high_since) = (true, None::<u64>);
        h.external = Some(Box::new(move |chip, cycle| {
            let now = out_pin(chip, 0);
            if now && !ma && rises < 1000 {
                rises += 1;
                // Rising edges: 1 nothing, 2 ack, 3-5 busy, 6 start, 7 CDS,
                // 8.. the 26 frame bits.
                slo = match rises {
                    1 => true,
                    2..=5 => false,
                    6 => true,
                    7 => false,
                    n if n <= 33 => list[next.min(2)] >> (33 - n) & 1 == 1,
                    _ => false,
                };
            }
            high_since = if now { high_since.or(Some(cycle)) } else { None };
            if rises >= 33 && high_since.is_some_and(|t| cycle - t > 100) {
                rises = 0;
                next += 1;
                slo = true;
            }
            ma = now;
            drive(chip, 0, slo);
        }));
        h.enable(1);
        let mut got = Vec::new();
        for _ in frames {
            h.write(reg::txf(0), 0);
            h.ticks(40 * 16 + 300);
            got.push(h.read(reg::rxf(0)));
        }
        // CDS (0) on top of the 26 frame bits.
        assert_eq!(got, frames);
        let parsed: Vec<_> = got.iter().map(|&w| biss::split(w, 18)).collect();
        assert_eq!(parsed, [Some((0, false, false)), Some((0x3_FFFF, false, true)), Some((123_456, true, false))]);
        assert_eq!(biss::split(frames[2] ^ 1 << 10, 18), None, "a corrupted bit");
    })
}

/// An SDI-12 sensor at address '0' on GPIO 0, `bit` clocks per bit: after
/// a break and a command ending with '!', it answers `answer` once the
/// recorder has released the line. Records the commands it got.
fn sdi12_sensor(bit: u64, answer: &'static str, commands: Rc<RefCell<Vec<String>>>) -> impl FnMut(&mut Chip<'_>, u64) {
    let mut high_since: Option<u64> = None;
    let mut awake = false;
    let (mut start, mut c) = (None::<u64>, 0u8);
    let mut text = String::new();
    let (mut reply, mut reply_at) = (Vec::<bool>::new(), 0u64);
    let mut line = false;
    move |chip, cycle| {
        let recorder = chip.uio_oe & 1 == 1;
        let mut level = recorder && chip.uio_out & 1 == 1;
        if !recorder && cycle >= reply_at {
            let i = ((cycle - reply_at) / bit) as usize;
            level = reply.get(i).copied().unwrap_or(false);
        }
        // Break: 12 bits high or more.
        high_since = if level { high_since.or(Some(cycle)) } else { None };
        if high_since.is_some_and(|t| cycle - t == 12 * bit) {
            awake = true;
            text.clear();
            start = None;
        }
        // Inverted 7E1 characters from the recorder, read mid-bit.
        if awake && start.is_none() && level && !line && high_since.is_some_and(|t| t == cycle) {
            start = Some(cycle);
            c = 0;
        }
        if let Some(s) = start {
            let t = cycle - s;
            if t > bit && t % bit == bit / 2 {
                let n = t / bit - 1;
                if n < 7 {
                    c |= u8::from(!level) << n;
                } else if n == 8 {
                    start = None;
                    text.push(c as char);
                    if c == b'!' {
                        commands.borrow_mut().push(text.clone());
                        awake = false;
                        reply.clear();
                        for b in answer.bytes() {
                            reply.push(true);
                            reply.extend((0..7).map(|i| b >> i & 1 == 0));
                            reply.push(b.count_ones() & 1 == 0);
                            reply.push(false);
                        }
                        reply_at = cycle + 5 * bit;
                    }
                }
            }
        }
        line = level;
        chip.uio_in = (chip.uio_in & !1) | u8::from(level);
    }
}

#[test]
fn sdi12_measurement() -> TestResult {
    use programs::sdi12;
    // 8 steps a bit at CLKDIV 1 (16 clocks instead of 833 us).
    let (tx, rx) = (sdi12::tx(8), sdi12::rx(8, 4));
    let commands = Rc::new(RefCell::new(Vec::new()));
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, jmp_pin: 0, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.external = Some(Box::new(sdi12_sensor(16, "00011\r\n", commands.clone())));
        h.enable(0b11);
        h.write(reg::txf(0), sdi12::BREAK);
        h.ticks(20 * 16);
        let mut got = Vec::new();
        feed(&mut h, 0, &sdi12::command("0M!"), |h| drain(h, 1, &mut got));
        for _ in 0..12 {
            h.ticks(160);
            drain(&mut h, 1, &mut got);
        }
        assert_eq!(*commands.borrow(), ["0M!"]);
        let text: String = got.iter().map(|&w| sdi12::decode(w).expect("parity") as char).collect();
        // The receiver reads the command go by, then the answer.
        assert_eq!(text, "0M!00011\r\n");
        assert_eq!(h.read(reg::IRQ) >> 4 & 1, 1, "the break is a framing error");
    })
}

#[test]
fn pattern_generator_and_logic_analyser() -> TestResult {
    use programs::parallel;
    // 4-bit patterns on GPIO 8 to 11 (a half-step stepper sequence), fed
    // back to inputs GPIO 8 to 11 and captured by SM1 after GPIO 11 rises.
    let (out, cap) = (parallel::out(4, 3), parallel::capture(4, 3, Some((3, true))));
    let sequence = [0b0001u32, 0b0011, 0b0010, 0b0110, 0b0100, 0b1100, 0b1000, 0b1001];
    let word = sequence.iter().enumerate().fold(0u32, |w, (i, &s)| w | s << (4 * i));
    with_chip(|mut h| {
        h.load_into(0b01, &out);
        h.load_into(0b10, &cap);
        h.configure(0, &out, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, ..Pins::default() } });
        h.configure(1, &cap, SmSetup { clkdiv: 0, pins: Pins { in_base: 8, ..Pins::default() } });
        h.external = Some(Box::new(|chip, _| {
            let v = chip.uo_out & 15;
            chip.ui_in = (chip.ui_in & !(15 << 3)) | v << 3;
        }));
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = lines.clone();
        h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push(chip.uo_out & 15)));
        for _ in 0..4 {
            h.write(reg::txf(0), word);
        }
        h.enable(0b11);
        h.ticks(4 * 8 * 3 + 50);
        // Each pattern 3 clocks, in order.
        let l = lines.borrow().clone();
        let start = l.iter().position(|&v| v == 1).unwrap();
        let held: Vec<u8> = l[start..start + 96].iter().step_by(3).copied().collect();
        assert_eq!(held, sequence.repeat(4).iter().map(|&s| s as u8).collect::<Vec<_>>());
        assert!(l[start..start + 96].chunks(3).all(|c| c[0] == c[1] && c[1] == c[2]));
        // The analyser started at the first pattern with GPIO 11 high (0b1100)
        // and sees the sequence from there, 3 clocks a sample.
        let words = read_words(&mut h, 1, 3);
        let samples: Vec<u32> = words.iter().flat_map(|&w| (0..8).map(move |i| w >> (4 * i) & 15)).collect();
        let from = sequence.iter().position(|&s| s == 0b1100).unwrap();
        let expected: Vec<u32> = sequence.iter().cycle().skip(from).take(24).copied().collect();
        assert_eq!(samples, expected);
    })
}

#[test]
fn i8080_display_bus() -> TestResult {
    use programs::parallel;
    // D0 to D7 on GPIO 0 to 7 (outputs), D/C on GPIO 8, /WR on GPIO 9.
    let program = parallel::i8080();
    let transfers = Rc::new(RefCell::new(Vec::new()));
    let sink = transfers.clone();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 0, side_base: 9, ..Pins::default() } });
        // /WR is low from reset until the program starts: the display
        // listens once it has seen /WR high (in a system, /CS high until then).
        let (mut wr, mut armed) = (false, false);
        h.external = Some(Box::new(move |chip, _| {
            let now = out_pin(chip, 1);
            if armed && now && !wr {
                sink.borrow_mut().push((out_pin(chip, 0), chip.uio_out));
            }
            armed |= now;
            wr = now;
        }));
        h.enable(1);
        // Column address set: 0x2A, then four data bytes.
        let words = [parallel::command(0x2A), parallel::data(0), parallel::data(0), parallel::data(0), parallel::data(0xEF)];
        for w in words {
            h.write(reg::txf(0), w);
        }
        h.ticks(100);
        assert_eq!(*transfers.borrow(), [(false, 0x2A), (true, 0), (true, 0), (true, 0), (true, 0xEF)]);
        assert_eq!(h.uio_oe(), 0xFF, "D0 to D7 driven");
    })
}

#[test]
fn sigma_delta_adc() -> TestResult {
    use programs::sensing;
    // A capacitor charged from the input and from GPIO 8 out through two
    // equal resistors; a comparator (capacitor above half the supply) on
    // input GPIO 8. Two input voltages, as fractions of the supply.
    let program = sensing::sigma_delta();
    for vin in [0.25f64, 0.7] {
        with_chip(|mut h| {
            h.load(&program);
            h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, in_base: 8, ..Pins::default() } });
            let mut vc = 0.5f64;
            h.external = Some(Box::new(move |chip, _| {
                let fb = if out_pin(chip, 0) { 1.0 } else { 0.0 };
                // Two equal resistors into the capacitor: from the input
                // and from the feedback output.
                vc += 0.002 * ((vin - vc) + (fb - vc));
                drive(chip, 0, vc > 0.5);
            }));
            h.enable(1);
            // A word every 384 clocks; the first ones settle the loop.
            let mut words = Vec::new();
            for _ in 0..24 {
                h.ticks(200);
                for _ in 0..2 {
                    if h.read(reg::FSTAT) >> 8 & 1 == 0 {
                        words.push(h.read(reg::rxf(0)));
                    }
                }
            }
            words.drain(..8);
            let ones: u32 = words.iter().map(|w| w.count_ones()).sum();
            let density = f64::from(ones) / (32.0 * words.len() as f64);
            assert!((density - vin).abs() < 0.03, "vin {vin}: density {density} over {} words", words.len());
        })?;
    }
    Ok(())
}

#[test]
fn capacitive_touch() -> TestResult {
    use programs::sensing;
    // Electrode on GPIO 0: an RC that discharges with time constant `tau`
    // clocks once released; the input reads high above half the supply.
    let program = sensing::touch();
    let mut times = Vec::new();
    for tau in [100.0f64, 140.0] {
        with_chip(|mut h| {
            h.load(&program);
            h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { set_base: 0, jmp_pin: 0, ..Pins::default() } });
            let mut v = 0.0f64;
            h.external = Some(Box::new(move |chip, _| {
                let driven = chip.uio_oe & 1 == 1;
                if driven {
                    v = if chip.uio_out & 1 == 1 { 1.0 } else { 0.0 };
                } else {
                    v -= v / tau;
                }
                chip.uio_in = (chip.uio_in & !1) | u8::from(v > 0.5);
            }));
            h.enable(1);
            let mut got = Vec::new();
            for _ in 0..3 {
                h.write(reg::txf(0), 0);
                h.ticks(400);
                got.push(h.read(reg::rxf(0)));
            }
            // ln 2 * tau clocks, in units of 2, within 3 units.
            let expected = tau * std::f64::consts::LN_2 / 2.0;
            assert!(got.iter().all(|&n| (f64::from(n) - expected).abs() <= 3.0), "tau {tau}: {got:?}");
            times.push(got[0]);
        })?;
    }
    assert!(times[1] > times[0] + 10, "a finger is seen: {times:?}");
    Ok(())
}

#[test]
fn keypad_scan() -> TestResult {
    use programs::sensing;
    // A 4x4 matrix: rows on GPIO 0 to 3 (open drain), columns on inputs
    // GPIO 8 to 11 with pull-ups. Keys (1, 2) and (3, 0) pressed.
    let program = sensing::keypad(4, 4, 4);
    let keys = [(1u8, 2u8), (3, 0)];
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { set_base: 0, in_base: 8, ..Pins::default() } });
        h.external = Some(Box::new(move |chip, _| {
            let mut cols = 15u8;
            for &(r, c) in &keys {
                let row_low = chip.uio_oe >> r & 1 == 1 && chip.uio_out >> r & 1 == 0;
                if row_low {
                    cols &= !(1 << c);
                }
            }
            chip.ui_in = (chip.ui_in & !(15 << 3)) | cols << 3;
        }));
        h.enable(1);
        h.write(reg::txf(0), 0);
        h.ticks(100);
        let word = h.read(reg::rxf(0));
        assert_eq!(sensing::pressed(word, 4, 4), keys.to_vec());
        assert_eq!(h.uio_oe() & 15, 0, "rows released after the scan");
    })
}
