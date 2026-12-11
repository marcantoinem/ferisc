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

#[test]
fn lin_frames() -> TestResult {
    use programs::{lin, uart};
    // Commander on SM0, a responder's receiver (uart::rx) on SM1, looped
    // back: header of frame 0x10, then a 3-byte response.
    let tx = lin::tx(8);
    let rx = uart::rx(8, 4);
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
        let data = [0x01u8, 0x80, 0xFF];
        let words: Vec<u32> = lin::header(0x10).into_iter().chain(lin::response(0x10, &data)).collect();
        h.enable(0b11);
        feed(&mut h, 0, &words, |_| {});
        h.ticks(8 * 16 * 10 + 400);
        // The break: 13 bits low, then the delimiter.
        let r = runs(&line.borrow());
        let low = r.iter().find(|x| !x.0).expect("a break");
        assert_eq!(low.1, 13 * 16, "break of 13 bits");
        assert_eq!(h.read(reg::IRQ) >> 4 & 1, 1, "the break is a framing error");
        let got: Vec<u8> = read_words(&mut h, 1, 6).iter().map(|w| (w >> 24) as u8).collect();
        let check = lin::checksum(lin::pid(0x10), &data, true);
        assert_eq!(got, [0x55, 0x50, 0x01, 0x80, 0xFF, check]);
        // The parity bits and checksums of the specification's examples.
        assert_eq!([0x00, 0x01, 0x3C, 0x3D, 0x10].map(lin::pid), [0x80, 0xC1, 0x3C, 0x7D, 0x50]);
        assert_eq!(lin::checksum(0x4A, &[0x55, 0x93, 0xE5], true), 0xE6);
        assert_eq!(lin::checksum(0x4A, &[0x55, 0x93, 0xE5], false), 0x31);
    })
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
    })
}

/// A clause 22 PHY at address `addr` with 32 registers, on MDIO (GPIO 0,
/// pull-up, open drain) and MDC (GPIO 8): reads MDIO on each rising edge of
/// MDC and drives its answer after it. Returns the frames it saw, as
/// (opcode, phy, register, data).
#[allow(clippy::type_complexity)]
fn mdio_phy(addr: u8, regs: Rc<RefCell<[u16; 32]>>, seen: Rc<RefCell<Vec<(u8, u8, u8, u16)>>>) -> impl FnMut(&mut Chip<'_>, u64) {
    let (mut mdc, mut ones, mut bits) = (false, 0usize, None::<Vec<bool>>);
    let mut drive_out: Option<bool> = None;
    let mut answer: Vec<bool> = Vec::new();
    move |chip, _| {
        let controller_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
        let line = !controller_low && drive_out != Some(false);
        let clk = out_pin(chip, 0);
        if clk && !mdc {
            match bits.as_mut() {
                None => {
                    if line {
                        ones += 1;
                    } else if ones >= 32 {
                        bits = Some(vec![false]);
                    } else {
                        ones = 0;
                    }
                }
                Some(b) => {
                    b.push(line);
                    let field = |b: &[bool], from: usize, n: usize| b[from..from + n].iter().fold(0u32, |v, &x| v << 1 | u32::from(x));
                    let n = b.len();
                    if n == 14 {
                        let (op, phy, reg) = (field(b, 2, 2), field(b, 4, 5), field(b, 9, 5));
                        if op == 0b10 && phy == u32::from(addr) {
                            let value = regs.borrow()[reg as usize];
                            // Turnaround: released, then 0; then the data.
                            answer = std::iter::once(false).chain((0..16).rev().map(|i| value >> i & 1 == 1)).collect();
                            answer.reverse();
                        }
                    }
                    if n >= 15 {
                        drive_out = answer.pop();
                    }
                    if n == 32 {
                        let (op, phy, reg, data) = (field(b, 2, 2), field(b, 4, 5), field(b, 9, 5), field(b, 16, 16));
                        if op == 0b01 && phy == u32::from(addr) {
                            regs.borrow_mut()[reg as usize] = data as u16;
                        }
                        seen.borrow_mut().push((op as u8, phy as u8, reg as u8, data as u16));
                        bits = None;
                        ones = 0;
                        drive_out = None;
                    }
                }
            }
        }
        mdc = clk;
        let line = !controller_low && drive_out != Some(false);
        chip.uio_in = (chip.uio_in & !1) | u8::from(line);
    }
}

#[test]
fn mdio_register_access() -> TestResult {
    use programs::mdio;
    let program = mdio::controller(3);
    let regs = Rc::new(RefCell::new([0u16; 32]));
    regs.borrow_mut()[2] = 0x0022; // PHY identifier 1
    regs.borrow_mut()[3] = 0x1622;
    let seen = Rc::new(RefCell::new(Vec::new()));
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.external = Some(Box::new(mdio_phy(1, regs.clone(), seen.clone())));
        let mdc = record(&mut h, |chip| out_pin(chip, 0));
        h.enable(1);
        let frames = [mdio::read(1, 2), mdio::read(1, 3), mdio::write(1, 4, 0x01E1), mdio::read(1, 4), mdio::read(7, 2)];
        for &w in &frames {
            h.write(reg::txf(0), w);
        }
        h.ticks(frames.len() * 64 * 12 + 200);
        let words = read_words(&mut h, 0, frames.len());
        let got: Vec<Option<u16>> = words.iter().map(|&w| mdio::result(w)).collect();
        assert_eq!(got[..2], [Some(0x0022), Some(0x1622)], "PHY identifier");
        assert_eq!(got[3], Some(0x01E1), "the register written");
        assert_eq!(got[4], None, "no PHY at address 7");
        assert_eq!(regs.borrow()[4], 0x01E1);
        assert_eq!(seen.borrow().len(), frames.len());
        assert_eq!(seen.borrow()[2], (0b01, 1, 4, 0x01E1), "write frame");
        // MDC: 64 periods of 6 steps per frame, 3 high, 3 low.
        let r = runs(&mdc.borrow());
        let highs = r.iter().filter(|x| x.0).count();
        assert_eq!(highs, 64 * frames.len());
        assert!(r[1..r.len() - 1].iter().filter(|x| x.0).all(|x| x.1 >= 6), "MDC high for 3 steps or more");
        // Clause 45 frames: start 00.
        assert_eq!(!mdio::c45_address(2, 1, 0x1234) >> 28, 0b0000);
        assert_eq!(!mdio::c45_read(2, 1) >> 28, 0b0011);
    })
}

#[test]
fn hd44780_display() -> TestResult {
    use programs::hd44780;
    // D4..D7 and RS on GPIO 8 to 12, E on GPIO 13; steps of 250 ns.
    let program = hd44780::write();
    let writes = Rc::new(RefCell::new(Vec::new()));
    let sink = writes.clone();
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 8, side_base: 13, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 14, pins });
        // The controller latches RS and the nibble as E falls.
        let mut e = false;
        h.external = Some(Box::new(move |chip, cycle| {
            let now = out_pin(chip, 5);
            if e && !now {
                sink.borrow_mut().push((cycle, chip.uo_out >> 4 & 1 == 1, chip.uo_out & 15));
            }
            e = now;
        }));
        let mut words = hd44780::init();
        words.push(hd44780::cursor(1, 3));
        words.extend(hd44780::text("Hi!"));
        h.enable(1);
        feed(&mut h, 0, &words, |_| {});
        h.ticks(60 * 3000);
        let w = writes.borrow().clone();
        let us = |a: u64, b: u64| (b - a) / 60;
        // Four single nibbles into 4-bit mode, waiting 4.1 ms then 100 us.
        let first: Vec<u8> = w[..4].iter().map(|x| x.2).collect();
        assert_eq!(first, [3, 3, 3, 2]);
        assert!(us(w[0].0, w[1].0) >= 4100 && us(w[1].0, w[2].0) >= 100 && us(w[2].0, w[3].0) >= 100);
        // Then bytes, high nibble first.
        let bytes: Vec<(bool, u8, u64)> = w[4..].chunks(2).map(|p| (p[0].1, p[0].2 << 4 | p[1].2, p[1].0)).collect();
        let got: Vec<(bool, u8)> = bytes.iter().map(|b| (b.0, b.1)).collect();
        assert_eq!(
            got,
            [(false, 0x28), (false, 0x0C), (false, 0x06), (false, 0x01), (false, 0xC3), (true, b'H'), (true, b'i'), (true, b'!')]
        );
        // Each byte waits out the one before it: 1.52 ms after clear.
        for pair in bytes.windows(2) {
            let need = if pair[0].1 == 0x01 && !pair[0].0 { 1520 } else { 37 };
            assert!(us(pair[0].2, pair[1].2) >= need, "{:02x} then {:02x}", pair[0].1, pair[1].1);
        }
        assert!(us(w[3].0, w[5].0) >= 100);
    })
}

/// An SPI device in `mode` with 16-bit frames on MOSI GPIO 8, SCK GPIO 9,
/// MISO input GPIO 8: answers `replies`, records what it receives.
fn spi_device(mode: u8, replies: Vec<u16>, got: Rc<RefCell<Vec<u16>>>) -> impl FnMut(&mut Chip<'_>, u64) {
    let cpol = mode >> 1 == 1;
    let cpha = mode & 1 == 1;
    let (mut sck, mut outs, mut samples) = (cpol, 0usize, 0usize);
    let mut word = 0u16;
    // Selected once SCK idles (it starts low on reset).
    let mut selected = false;
    move |chip, _| {
        let now = out_pin(chip, 1);
        if !selected {
            selected = now == cpol;
            sck = now;
        }
        if selected && now != sck {
            let leading = sck == cpol;
            // CPHA 0: read on the leading edge, shift on the trailing one.
            if leading != cpha {
                word = word << 1 | u16::from(out_pin(chip, 0));
                samples += 1;
                if samples % 16 == 0 {
                    got.borrow_mut().push(word);
                }
            } else {
                outs += 1;
            }
        }
        sck = now;
        let index = if cpha { outs.wrapping_sub(1) } else { outs };
        let bit = replies.get(index / 16).is_some_and(|r| r >> (15 - index % 16) & 1 == 1);
        drive(chip, 0, bit);
    }
}

#[test]
fn spi_master_all_modes() -> TestResult {
    use programs::spi;
    let sent = [0xA5C3u16, 0x0F0F, 0x8001];
    let replies = vec![0x1234u16, 0xBEEF, 0x7FFE];
    for mode in 0..4u8 {
        let program = spi::master_mode(mode, 3, 2, 16);
        let got = Rc::new(RefCell::new(Vec::new()));
        with_chip(|mut h| {
            h.load(&program);
            let pins = Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() };
            h.configure(0, &program, SmSetup { clkdiv: 1, pins });
            h.external = Some(Box::new(spi_device(mode, replies.clone(), got.clone())));
            let sck = record(&mut h, |chip| out_pin(chip, 1));
            h.enable(1);
            for &w in &sent {
                h.write(reg::txf(0), u32::from(w) << 16);
            }
            h.ticks(3 * 16 * 10 + 200);
            assert_eq!(*got.borrow(), sent, "mode {mode}: MOSI");
            let words: Vec<u16> = read_words(&mut h, 0, 3).iter().map(|&w| w as u16).collect();
            assert_eq!(words, replies, "mode {mode}: MISO");
            let s = sck.borrow();
            let idle = mode >> 1 == 1;
            // SCK is low from reset until the state machine runs.
            assert!(s[s.len() - 10..].iter().all(|&x| x == idle), "mode {mode}: SCK idle");
            let r = runs(&s);
            let from = r.iter().position(|x| x.0 == idle).unwrap();
            let active: Vec<usize> = r[from..].iter().filter(|x| x.0 != idle).map(|x| x.1).collect();
            assert_eq!(active.len(), 48);
            assert!(active.iter().all(|&n| n == 4), "mode {mode}: SCK active for 2 steps");
        })?;
    }
    Ok(())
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
fn ssi_encoder_positions() -> TestResult {
    use programs::ssi;
    // A 13-bit Gray code encoder: latches on the first falling CLK edge,
    // puts the next bit out on each rising edge, holds DATA low for a
    // monoflop time after the last bit, then high.
    let program = ssi::read(13, 3);
    let positions = [0u32, 1, 4095, 8191, 5000];
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { side_base: 8, in_base: 8, ..Pins::default() } });
        let (mut clk, mut latched, mut index, mut next) = (false, None::<u32>, 0usize, 0usize);
        let mut high_since: Option<u64> = None;
        let list = positions;
        h.external = Some(Box::new(move |chip, cycle| {
            let now = out_pin(chip, 0);
            if clk && !now && latched.is_none() {
                latched = Some(ssi::binary_to_gray(list[next.min(list.len() - 1)]));
                next += 1;
                index = 0;
            } else if !clk && now && latched.is_some() {
                index += 1;
            }
            high_since = if now { high_since.or(Some(cycle)) } else { None };
            if index > 13 && high_since.is_some_and(|t| cycle - t > 100) {
                latched = None;
            }
            let data = match latched {
                None => true,
                Some(_) if index == 0 => true,
                Some(g) if index <= 13 => g >> (13 - index) & 1 == 1,
                Some(_) => false,
            };
            drive(chip, 0, data);
            clk = now;
        }));
        h.enable(1);
        let mut got = Vec::new();
        for _ in positions {
            h.write(reg::txf(0), 0);
            h.ticks(14 * 12 + 300);
            got.push(ssi::gray_to_binary(h.read(reg::rxf(0))));
        }
        assert_eq!(got, positions);
        assert_eq!(ssi::gray_to_binary(ssi::binary_to_gray(0xDEAD_BEEF)), 0xDEAD_BEEF);
    })
}

#[test]
fn tm1637_display() -> TestResult {
    use programs::{i2c, tm1637};
    // DIO GPIO 0, CLK GPIO 1, open drain; the TM1637 acknowledges every
    // byte. Decoded: commands of bytes, LSB first.
    let program = i2c::controller(2);
    let commands = Rc::new(RefCell::new(Vec::<Vec<u8>>::new()));
    let sink = commands.clone();
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 0, in_base: 0, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let (mut sda, mut scl) = (true, true);
        let (mut bits, mut nbits, mut ack) = (0u8, 0usize, false);
        let mut current: Option<Vec<u8>> = None;
        h.external = Some(Box::new(move |chip, _| {
            let driven = |n: u8| chip.uio_oe >> n & 1 == 1 && chip.uio_out >> n & 1 == 0;
            let (d, c) = (!driven(0) && !ack, !driven(1));
            if c && scl && d != sda {
                if !d {
                    current = Some(Vec::new()); // start
                    nbits = 0;
                } else if let Some(cmd) = current.take() {
                    sink.borrow_mut().push(cmd); // stop
                }
            }
            if c && !scl && current.is_some() {
                if nbits < 8 {
                    bits = bits >> 1 | u8::from(d) << 7;
                }
                nbits += 1;
                if nbits == 8 {
                    current.as_mut().unwrap().push(bits);
                }
            }
            if !c && scl && current.is_some() {
                // ACK from the falling edge after bit 8 to the one after it.
                ack = nbits == 8;
                if nbits == 9 {
                    nbits = 0;
                }
            }
            (sda, scl) = (!driven(0) && !ack, c);
            chip.uio_in = (chip.uio_in & !3) | u8::from(sda) | u8::from(scl) << 1;
        }));
        h.enable(1);
        let digits = tm1637::hex(0x1A2F, 4);
        let words = tm1637::display(&digits, 5);
        feed(&mut h, 0, &words, |h| while h.read(reg::FSTAT) >> 8 & 1 == 0 { h.read(reg::rxf(0)); });
        h.ticks(9 * 4 * 12);
        assert_eq!(digits, [0x06, 0x77, 0x5B, 0x71]);
        assert_eq!(*commands.borrow(), [vec![0x40], vec![0xC0, 0x06, 0x77, 0x5B, 0x71], vec![0x8D]]);
    })
}

#[test]
fn rs485_driver_enable() -> TestResult {
    use programs::rs485;
    // DI GPIO 8, DE GPIO 9; 8 steps per bit at CLKDIV 1.
    let program = rs485::tx(8, 8);
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, side_base: 9, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = lines.clone();
        h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push((out_pin(chip, 0), out_pin(chip, 1)))));
        h.enable(1);
        // Three bytes back to back, a pause, then one byte.
        for b in [0x41u32, 0x00, 0xFF] {
            h.write(reg::txf(0), b);
        }
        h.ticks(3 * 160 + 300);
        h.write(reg::txf(0), 0x5A);
        h.ticks(160 + 200);
        let l = lines.borrow();
        let di: Vec<bool> = l.iter().map(|x| x.0).collect();
        let de: Vec<bool> = l.iter().map(|x| x.1).collect();
        let frames = uart_frames(&di, 16, 8, 1);
        assert_eq!(frames, [(0x41, true), (0x00, true), (0xFF, true), (0x5A, true)]);
        // DE: two pulses, high from the first start bit to the end of the
        // last stop bit.
        let r = runs(&de);
        let pulses: Vec<(usize, usize)> = r
            .iter()
            .scan(0usize, |at, x| {
                let start = *at;
                *at += x.1;
                Some((x.0, start, x.1))
            })
            .filter(|x| x.0)
            .map(|x| (x.1, x.2))
            .collect();
        assert_eq!(pulses.len(), 2, "{pulses:?}");
        assert_eq!(pulses[0].1, 3 * 160, "DE over three bytes");
        assert_eq!(pulses[1].1, 162, "DE over one byte, from one step before it");
        let first_start = di.iter().position(|&x| !x).unwrap();
        assert_eq!(pulses[0].0, first_start, "DE rises with the start bit");
    })
}

#[test]
fn sbus_frames() -> TestResult {
    use programs::sbus;
    // Transmitter on SM0 looped back to the receiver on SM1 (GPIO 8,
    // inverted line); 10 steps per bit at CLKDIV 1 instead of 59.
    let (tx, rx) = (sbus::tx(), sbus::rx(4));
    let mut channels = [0u16; 16];
    for (i, c) in channels.iter_mut().enumerate() {
        *c = 172 + 100 * i as u16;
    }
    channels[15] = 2047;
    let frame = sbus::encode(&channels, 0b1001);
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.external = Some(Box::new(|chip, _| {
            let level = out_pin(chip, 0);
            drive(chip, 0, level);
        }));
        let line = record(&mut h, |chip| out_pin(chip, 0));
        h.enable(0b11);
        let words: Vec<u32> = frame.iter().map(|&b| sbus::word(b)).collect();
        let mut got = Vec::new();
        feed(&mut h, 0, &words, |h| {
            while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                got.push(h.read(reg::rxf(1)));
            }
        });
        for _ in 0..12 {
            h.ticks(240);
            while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                got.push(h.read(reg::rxf(1)));
            }
        }
        let bytes: Vec<u8> = got.iter().map(|&w| sbus::byte(w).expect("parity")).collect();
        assert_eq!(bytes, frame);
        let (ch, flags) = sbus::decode(&frame.try_into().unwrap()).expect("header and footer");
        assert_eq!(ch, channels);
        assert_eq!(flags, 0b1001);
        assert_eq!(h.read(reg::IRQ) >> 4 & 1, 0, "no framing error");
        // On the wire: inverted 8E2, a start bit high for 10 steps.
        let first = runs(&line.borrow()).iter().find(|r| r.0).map(|r| r.1);
        assert_eq!(first, Some(20), "start bit of byte 0x0F: high, then data bit 0 low");
        assert_eq!(sbus::byte((0x0F | 1 << 8) << 23), None, "a parity error");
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
fn apa102_and_max7219() -> TestResult {
    use programs::{apa102, max7219, shift_register, spi};
    // APA102 chain on SM0 (data GPIO 8, clock GPIO 9), MAX7219 on SM1
    // (DIN GPIO 10, CLK GPIO 11, LOAD GPIO 12).
    let leds = spi::master(2, 2, 32);
    let display = shift_register::out(16);
    let colours = [(255u8, 0u8, 0u8, 31u8), (0, 128, 255, 4)];
    with_chip(|mut h| {
        h.load_into(0b01, &leds);
        h.load_into(0b10, &display);
        h.configure(0, &leds, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, side_base: 9, ..Pins::default() } });
        h.configure(1, &display, SmSetup { clkdiv: 0, pins: Pins { out_base: 10, side_base: 11, ..Pins::default() } });
        let led_bits = Rc::new(RefCell::new(Vec::new()));
        let latched = Rc::new(RefCell::new(Vec::new()));
        let (lsink, msink) = (led_bits.clone(), latched.clone());
        let (mut ck, mut mck, mut load, mut shift) = (false, false, false, 0u16);
        h.external = Some(Box::new(move |chip, _| {
            let c = out_pin(chip, 1);
            if c && !ck {
                lsink.borrow_mut().push(out_pin(chip, 0));
            }
            ck = c;
            let (d, m, l) = (out_pin(chip, 2), out_pin(chip, 3), out_pin(chip, 4));
            if m && !mck {
                shift = shift << 1 | u16::from(d);
            }
            if l && !load {
                msink.borrow_mut().push(shift);
            }
            (mck, load) = (m, l);
        }));
        h.enable(0b11);
        let words = apa102::frames(&colours);
        let mut setup = max7219::init(true, 8).to_vec();
        setup.extend(max7219::digits(&[1, 2, 3]));
        feed(&mut h, 0, &words, |_| {});
        feed(&mut h, 1, &setup, |_| {});
        h.ticks(400);
        let bits = led_bits.borrow();
        let frames: Vec<u32> = bits.chunks(32).map(|c| c.iter().fold(0u32, |v, &b| v << 1 | u32::from(b))).collect();
        assert_eq!(frames, [0, 0xFF00_00FF, 0xE4FF_8000, 0]);
        let regs: Vec<(u8, u8)> = latched.borrow().iter().map(|&w| ((w >> 8) as u8, w as u8)).collect();
        assert_eq!(regs, [(0x0F, 0), (0x0B, 7), (0x09, 0xFF), (0x0A, 8), (0x0C, 1), (1, 1), (2, 2), (3, 3)]);
    })
}

/// Bits of `words`, first at the top.
fn word_bits(words: &[u32]) -> Vec<bool> {
    words.iter().flat_map(|&w| (0..32).rev().map(move |i| w >> i & 1 == 1)).collect()
}

#[test]
fn manchester_stream() -> TestResult {
    use programs::manchester;
    // TX on SM0 and RX on SM1, half bits of 8 steps, the TX 3 % slow.
    let (tx, rx) = (manchester::tx(8), manchester::rx(8));
    let data = [0x5555_5555u32, 0xD391_A5C3, 0x0000_0000, 0xFFFF_FFFF, 0x1234_5678];
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, ..Pins::default() } });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins: Pins { in_base: 8, jmp_pin: 8, ..Pins::default() } });
        // The transmitter 3 % slow: 2.0625 clocks a step.
        h.set_clkdiv(0, 1, 16);
        h.external = Some(Box::new(|chip, _| {
            let level = out_pin(chip, 0);
            drive(chip, 0, level);
        }));
        for &w in &data[..4] {
            h.write(reg::txf(0), w);
        }
        h.enable(0b11);
        h.write(reg::txf(0), data[4]);
        let mut got = Vec::new();
        for _ in 0..8 {
            h.ticks(600);
            while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                got.push(h.read(reg::rxf(1)));
            }
        }
        // The payload after the 0101... preamble, as sent.
        let rx_bits = word_bits(&got);
        let payload = word_bits(&data[1..]);
        let found = rx_bits.windows(payload.len()).any(|w| w == &payload[..]);
        assert!(found, "payload not found in {got:08x?}");
    })
}

#[test]
fn midi_messages() -> TestResult {
    use programs::{midi, uart};
    let (tx, rx) = (uart::tx(8), uart::rx(8, 4));
    let messages: Vec<u32> = [
        midi::note_on(0, 60, 100).to_vec(),
        midi::control_change(9, 7, 127).to_vec(),
        midi::program_change(2, 5).to_vec(),
        midi::pitch_bend(1, 8192).to_vec(),
        midi::note_off(0, 60, 0).to_vec(),
    ]
    .concat();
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
        let wire = record(&mut h, |chip| out_pin(chip, 0));
        h.enable(0b11);
        let mut got = Vec::new();
        feed(&mut h, 0, &messages, |h| {
            while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                got.push((h.read(reg::rxf(1)) >> 24) as u8);
            }
        });
        for _ in 0..6 {
            h.ticks(200);
            while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                got.push((h.read(reg::rxf(1)) >> 24) as u8);
            }
        }
        assert_eq!(uart_frames(&wire.borrow(), 16, 8, 1).len(), messages.len());
        assert_eq!(h.read(reg::IRQ) >> 4 & 1, 0, "no framing error");
        let parsed = midi::parse(&got);
        assert_eq!(
            parsed,
            [
                (0x90, vec![60, 100]),
                (0xB9, vec![7, 127]),
                (0xC2, vec![5]),
                (0xE1, vec![0, 64]),
                (0x80, vec![60, 0]),
            ]
        );
        // Running status and a real-time clock in the middle of a message.
        assert_eq!(midi::parse(&[0x90, 60, 0xF8, 100, 62, 90]), [(0xF8, vec![]), (0x90, vec![60, 100]), (0x90, vec![62, 90])]);
        assert_eq!(midi::step_hz(), 250_000);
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
fn qspi_flash_read() -> TestResult {
    use programs::qspi;
    // IO0..IO3 on GPIO 0 to 3, SCK GPIO 8, CS GPIO 9. A flash model:
    // command and address on IO0 as SCK rises, 8 dummy clocks, then
    // nibbles put out as SCK falls.
    let program = qspi::read();
    let memory: Vec<u8> = (0..1024u32).map(|i| (i * 7 + 3) as u8).collect();
    let commands = Rc::new(RefCell::new(Vec::new()));
    let sink = commands.clone();
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        let (mut sck, mut rises, mut cmd, mut out) = (false, 0usize, 0u32, 0xFu8);
        let mem = memory.clone();
        h.external = Some(Box::new(move |chip, _| {
            let (s, cs) = (out_pin(chip, 0), out_pin(chip, 1));
            if cs {
                rises = 0;
                cmd = 0;
                out = 0xF;
            } else if s && !sck {
                if rises < 32 {
                    let io0 = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 1;
                    cmd = cmd << 1 | u32::from(io0);
                    if rises == 31 {
                        sink.borrow_mut().push(cmd);
                    }
                }
                rises += 1;
            } else if !s && sck && rises >= 40 && cmd >> 24 == 0x6B {
                let n = rises - 40;
                let byte = mem[((cmd & 0xFF_FFFF) as usize + n / 2) % mem.len()];
                out = if n % 2 == 0 { byte >> 4 } else { byte & 15 };
            }
            sck = s;
            chip.uio_in = (chip.uio_in & !15) | out;
        }));
        h.enable(1);
        let mut words = Vec::new();
        for (address, count) in [(0x100u32, 3u32), (0x3FE, 1)] {
            h.write(reg::txf(0), qspi::read_command(address));
            h.write(reg::txf(0), count - 1);
            h.ticks(4 * (40 + 8 * count as usize * 3) + 100);
            words.extend(read_words(&mut h, 0, count as usize));
            let expected: Vec<u32> = (0..count as usize)
                .map(|w| (0..4).fold(0u32, |v, b| v << 8 | u32::from(memory[(address as usize + 4 * w + b) % 1024])))
                .collect();
            assert_eq!(words[words.len() - count as usize..], expected, "read at {address:#x}");
        }
        assert_eq!(*commands.borrow(), [0x6B00_0100, 0x6B00_03FE]);
    })
}

/// An SMBus device at `address` (GPIO 0 SDA, GPIO 1 SCL, open drain): its
/// register file answers Read Word with PEC, Write Word transactions are
/// recorded.
fn smbus_device(address: u8, regs: [[u8; 2]; 4], writes: Rc<RefCell<Vec<Vec<u8>>>>) -> impl FnMut(&mut Chip<'_>, u64) {
    use programs::smbus;
    let (mut sda, mut scl) = (true, true);
    let (mut index, mut byte, mut bytes) = (0usize, 0u8, Vec::<u8>::new());
    let (mut active, mut sending, mut tx) = (false, false, Vec::<u8>::new());
    let mut drive_low = false;
    let mut regs = regs;
    move |chip, _| {
        let driven = |n: u8| chip.uio_oe >> n & 1 == 1 && chip.uio_out >> n & 1 == 0;
        let (d, c) = (!driven(0) && !drive_low, !driven(1));
        if c && scl && d != sda {
            if !d {
                // (Repeated) start.
                active = true;
                sending = false;
                index = 0;
                if bytes.first().is_some_and(|&a| a >> 1 != address) {
                    bytes.clear();
                }
            } else {
                // Stop: a write transaction ends.
                if active && bytes.len() >= 2 && bytes[0] & 1 == 0 && bytes[0] >> 1 == address {
                    let cmd = bytes[1] as usize & 3;
                    if bytes.len() == 5 && smbus::pec(&bytes[..4]) == bytes[4] {
                        regs[cmd] = [bytes[2], bytes[3]];
                    }
                    writes.borrow_mut().push(bytes.clone());
                }
                bytes.clear();
                active = false;
            }
        }
        if active && c && !scl {
            // Rising edge of SCL: a bit.
            if index < 8 && !sending {
                byte = byte << 1 | u8::from(d);
            }
            index += 1;
            if index == 8 && !sending {
                bytes.push(byte);
            }
        }
        if active && !c && scl {
            // Falling edge: what the device drives next.
            drive_low = false;
            if index == 8 {
                let ours = bytes.first().is_some_and(|&a| a >> 1 == address);
                if !sending && ours {
                    drive_low = true; // ACK
                    if bytes.len() == 3 && bytes[2] & 1 == 1 {
                        // Read Word: the register's two bytes and the PEC.
                        let r = regs[bytes[1] as usize & 3];
                        let mut all = bytes.clone();
                        all.extend_from_slice(&r);
                        tx = vec![r[0], r[1], smbus::pec(&all)];
                        tx.reverse();
                    }
                }
            } else if index == 9 {
                index = 0;
                if !tx.is_empty() && (sending || bytes.len() == 3) && (!sending || !d) {
                    sending = true;
                    byte = tx.pop().unwrap();
                } else if sending {
                    sending = false;
                }
            }
            if sending && index < 8 {
                drive_low = byte >> (7 - index) & 1 == 0;
            }
        }
        sda = !driven(0) && !drive_low;
        scl = c;
        chip.uio_in = (chip.uio_in & !3) | u8::from(sda) | u8::from(scl) << 1;
    }
}

#[test]
fn smbus_with_pec() -> TestResult {
    use programs::{i2c, smbus};
    let program = i2c::controller(2);
    let writes = Rc::new(RefCell::new(Vec::new()));
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { set_base: 0, in_base: 0, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        h.external = Some(Box::new(smbus_device(0x5A, [[0x11, 0x22], [0, 0], [0, 0], [0, 0]], writes.clone())));
        h.enable(1);
        let mut got = Vec::new();
        let mut run = |h: &mut Harness<'_>, words: Vec<u32>| {
            let n = words.len();
            feed(h, 0, &words, |h| {
                while h.read(reg::FSTAT) >> 8 & 1 == 0 {
                    got.push(h.read(reg::rxf(0)));
                }
            });
            h.ticks(n * 9 * 16 + 200);
            while h.read(reg::FSTAT) >> 8 & 1 == 0 {
                got.push(h.read(reg::rxf(0)));
            }
            std::mem::take(&mut got)
        };
        let w = run(&mut h, smbus::write(0x5A, 0x02, &[0x34, 0x12]));
        assert!(w.iter().all(|&x| x & 1 == 0), "every byte acknowledged");
        let r = run(&mut h, smbus::read(0x5A, 0x02, 2));
        assert_eq!(smbus::check_read(0x5A, 0x02, &r), Some(vec![0x34, 0x12]), "Read Word, PEC checked");
        let r0 = run(&mut h, smbus::read(0x5A, 0x00, 2));
        assert_eq!(smbus::check_read(0x5A, 0x00, &r0), Some(vec![0x11, 0x22]));
        let mut bad = r0.clone();
        bad[3] ^= 2;
        assert_eq!(smbus::check_read(0x5A, 0x00, &bad), None, "a corrupted byte");
        let none = run(&mut h, smbus::write(0x33, 0x00, &[1]));
        assert_eq!(none[0] & 1, 1, "no device at 0x33");
        assert_eq!(writes.borrow()[0], [0xB4, 0x02, 0x34, 0x12, smbus::pec(&[0xB4, 0x02, 0x34, 0x12])]);
        // The SMBus specification's example: CRC-8 of "123456789" is 0xF4.
        assert_eq!(smbus::pec(b"123456789"), 0xF4);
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
