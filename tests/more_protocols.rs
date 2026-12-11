//! The second set of protocol programs of `ferisc::programs`, run on the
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

/// Reads `n` words from an RX FIFO.
fn read_words(h: &mut Harness<'_>, sm: u8, n: usize) -> Vec<u32> {
    (0..n).map(|_| h.read(reg::rxf(sm))).collect()
}

#[test]
fn pwm_levels() -> TestResult {
    use programs::pwm;
    let program = pwm::out();
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        let line = record(&mut h, |chip| out_pin(chip, 0));
        let p = 20u32;
        h.write(reg::txf(0), p);
        h.enable(1);
        for level in [5u32, 0, p, p + 1, 13] {
            h.write(reg::txf(0), level);
            let from = line.borrow().len();
            h.ticks(6 * (4 * p as usize + 8));
            let samples = line.borrow()[from..].to_vec();
            let r = runs(&samples);
            // Whole periods in the middle of the run.
            if level > p {
                let tail = &samples[samples.len() - 4 * (4 * p as usize + 8)..];
                assert!(tail.iter().all(|&s| !s), "level {level}: always low");
                continue;
            }
            let highs: Vec<usize> = r[2..r.len() - 1].iter().filter(|x| x.0).map(|x| x.1).collect();
            let lows: Vec<usize> = r[2..r.len() - 1].iter().filter(|x| !x.0).map(|x| x.1).collect();
            assert!(highs.iter().all(|&n| n == 4 * level as usize + 6), "level {level}: high {highs:?}");
            assert!(
                lows.iter().all(|&n| n == 4 * (p - level) as usize + 2),
                "level {level}: low {lows:?}"
            );
            assert_eq!(pwm::period(4 * p + 8), p);
            assert_eq!(pwm::level(4 * level + 6), level);
        }
    })
}

#[test]
fn pulse_widths() -> TestResult {
    let program = programs::pulse::high_width();
    let widths = [7usize, 10, 11, 100, 1001];
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(1, &program, SmSetup { clkdiv: 0, pins });
        let mut wave = vec![false; 50];
        for &w in &widths {
            wave.extend(vec![true; w]);
            wave.extend(vec![false; 40]);
        }
        let start = h.cycle;
        h.external = Some(Box::new(move |chip, cycle| {
            let i = ((cycle - start) as usize).min(wave.len() - 1);
            drive(chip, 0, wave[i]);
        }));
        h.enable(0b10);
        h.ticks(1500 + 50 * widths.len());
        let got = read_words(&mut h, 1, widths.len());
        for (&w, &n) in widths.iter().zip(&got) {
            let n = n as usize;
            assert!(2 * n + 2 >= w && 2 * n <= w + 1, "width {w}: {n} units");
        }
    })
}

#[test]
fn ultrasonic_ranger() -> TestResult {
    // A sensor that answers a trigger with a 3,000-clock echo, 500 clocks
    // after the trigger falls.
    let program = programs::pulse::ranger(10);
    let echo = 3000u64;
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(2, &program, SmSetup { clkdiv: 1, pins });
        let trigger = record(&mut h, |chip| out_pin(chip, 0));
        let mut fell: Option<u64> = None;
        let mut last = false;
        h.external = Some(Box::new(move |chip, cycle| {
            let t = out_pin(chip, 0);
            if last && !t {
                fell = Some(cycle);
            }
            last = t;
            let high = fell.is_some_and(|f| cycle >= f + 500 && cycle < f + 500 + echo);
            drive(chip, 0, high);
        }));
        h.enable(0b100);
        h.write(reg::txf(2), 0);
        h.ticks(5000);
        let n = h.read(reg::rxf(2)) as u64;
        // Units of 2 steps of 2 clocks.
        assert!((4 * n).abs_diff(echo) <= 8, "echo of {echo} clocks: {n} units");
        let pulses: Vec<usize> = runs(&trigger.borrow()).iter().filter(|r| r.0).map(|r| r.1).collect();
        assert_eq!(pulses, [20], "one trigger of 10 steps");
    })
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
        for f in frames {
            h.write(reg::txf(0), f << 6);
        }
        h.enable(0b11);
        h.ticks(3 * 26 * 200 + 500);
        let bits: Vec<bool> = frames.iter().flat_map(|&f| (0..26).rev().map(move |i| f >> i & 1 == 1)).collect();
        assert_eq!(*pulses.borrow(), bits, "pulses on the wire");
        assert_eq!(read_words(&mut h, 1, 3), frames, "frames received");
    })
}

#[test]
fn shift_register_chains() -> TestResult {
    use programs::shift_register;
    let out = shift_register::out(16);
    let input = shift_register::input(16);
    with_chip(|mut h| {
        h.load_into(0b01, &out);
        h.load_into(0b10, &input);
        // 74HC595 x 2: SER GPIO 8, SRCLK GPIO 9, RCLK GPIO 10.
        h.configure(0, &out, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, side_base: 9, ..Pins::default() } });
        // 74HC165 x 2: QH on input GPIO 8, CLK GPIO 12, SH/LD GPIO 13.
        h.configure(1, &input, SmSetup { clkdiv: 1, pins: Pins { in_base: 8, side_base: 12, ..Pins::default() } });
        let latched = Rc::new(RefCell::new(Vec::new()));
        let sink = latched.clone();
        let (mut shift, mut srclk, mut rclk) = (0u16, false, false);
        let parallel = 0xBEEFu16;
        let (mut reg165, mut clk165) = (0u16, false);
        h.external = Some(Box::new(move |chip, _| {
            let (ser, sc, rc) = (out_pin(chip, 0), out_pin(chip, 1), out_pin(chip, 2));
            if sc && !srclk {
                shift = shift << 1 | u16::from(ser);
            }
            if rc && !rclk {
                sink.borrow_mut().push(shift);
            }
            (srclk, rclk) = (sc, rc);
            let (c, ld) = (out_pin(chip, 4), out_pin(chip, 5));
            if !ld {
                reg165 = parallel;
            } else if c && !clk165 {
                reg165 <<= 1;
            }
            clk165 = c;
            drive(chip, 0, reg165 >> 15 & 1 == 1);
        }));
        h.enable(0b11);
        for v in [0xA5C3u32, 0x0001, 0x8000] {
            h.write(reg::txf(0), v << 16);
        }
        h.write(reg::txf(1), 0);
        h.ticks(400);
        assert_eq!(*latched.borrow(), [0xA5C3, 0x0001, 0x8000], "74HC595 outputs");
        assert_eq!(h.read(reg::rxf(1)), u32::from(parallel), "74HC165 inputs");
    })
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
fn clock_square_and_bursts() -> TestResult {
    use programs::clock;
    let square = clock::square(2, 3);
    let burst = clock::burst(3, 4);
    with_chip(|mut h| {
        h.load_into(0b01, &square);
        h.load_into(0b10, &burst);
        h.configure(0, &square, SmSetup { clkdiv: 1, pins: Pins { side_base: 8, ..Pins::default() } });
        h.configure(1, &burst, SmSetup { clkdiv: 0, pins: Pins { side_base: 9, ..Pins::default() } });
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = lines.clone();
        h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push((out_pin(chip, 0), out_pin(chip, 1)))));
        h.enable(0b11);
        h.write(reg::txf(1), 4);
        h.ticks(200);
        h.write(reg::txf(1), 0);
        h.ticks(100);
        let l = lines.borrow().clone();
        let sq = runs(&l.iter().map(|x| x.0).collect::<Vec<_>>());
        assert!(sq[1..sq.len() - 1].iter().all(|r| r.1 == if r.0 { 4 } else { 6 }), "square {sq:?}");
        let b = runs(&l.iter().map(|x| x.1).collect::<Vec<_>>());
        let pulses: Vec<usize> = b.iter().filter(|r| r.0).map(|r| r.1).collect();
        assert_eq!(pulses, [3; 6], "5 then 1 pulses of 3 steps");
        let gaps: Vec<usize> = b[1..b.len() - 1].iter().filter(|r| !r.0).map(|r| r.1).collect();
        assert_eq!(&gaps[..4], &[4; 4], "4 steps low inside a burst");
        assert_eq!(read_words(&mut h, 1, 2).len(), 2);
        assert_eq!(h.read(reg::FSTAT) >> 9 & 1, 1, "one word per burst");
    })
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

#[test]
fn i2s_receiver() -> TestResult {
    use programs::i2s;
    let program = i2s::rx(16);
    let samples: Vec<(u16, u16)> = (0..6u16).map(|i| (0x1357 ^ (i * 0x1111), 0x8000 | i)).collect();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(3, &program, SmSetup { clkdiv: 1, pins: Pins { side_base: 8, in_base: 8, ..Pins::default() } });
        h.external = Some(Box::new(i2s_adc(samples.clone())));
        h.enable(0b1000);
        h.ticks(7 * 32 * 8 + 100);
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

#[test]
fn uart_frames_with_parity() -> TestResult {
    use programs::uart::{self, Parity};
    // 8E2 from SM0 to SM1: 9 data bits (the parity on top), 2 stop bits.
    let tx = uart::tx_frame(8, 9, 2);
    let rx = uart::rx_frame(8, 9, 4);
    let bytes = [0x00u32, 0x01, 0x7F, 0xFF, 0xA5];
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        h.external = Some(Box::new(|chip, _| {
            let level = out_pin(chip, 0);
            drive(chip, 0, level);
        }));
        let line = record(&mut h, |chip| out_pin(chip, 0));
        for b in bytes {
            h.write(reg::txf(0), uart::with_parity(b, 8, Parity::Even));
        }
        h.enable(0b11);
        h.ticks(5 * 12 * 16 + 300);
        let frames = uart_frames(&line.borrow(), 16, 9, 2);
        let expected: Vec<(u32, bool)> = bytes.iter().map(|&b| (uart::with_parity(b, 8, Parity::Even), true)).collect();
        assert_eq!(frames, expected, "on the wire");
        // Even parity: 9 bits with an even number of ones.
        assert!(frames.iter().all(|f| f.0.count_ones() % 2 == 0));
        let got: Vec<Option<u32>> = read_words(&mut h, 1, 5)
            .iter()
            .map(|&w| uart::check_parity(w >> 23, 8, Parity::Even))
            .collect();
        assert_eq!(got, bytes.map(Some));
        assert_eq!(uart::check_parity(0x100, 8, Parity::Even), None);
        assert_eq!(uart::check_parity(0x100, 8, Parity::Odd), Some(0));
        assert_eq!(h.read(reg::IRQ) & 1 << 4, 0, "no framing error");
    })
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
        h.enable(1);
        h.write(reg::txf(0), 0);
        h.ticks(60 * (1100 + 200 + 40 * 130 + 200));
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
