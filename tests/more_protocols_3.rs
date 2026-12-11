//! The fourth set of protocol programs of `ferisc::programs`, run on the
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

/// Bits of a biphase mark coded line sampled every clock, `half` clocks a
/// half bit: a 1 when a bit has a transition in its middle.
fn bmc_bits(samples: &[bool], half: usize) -> Vec<bool> {
    let r = runs(samples);
    let mut bits = Vec::new();
    let mut i = 1; // the leading idle low run
    while i < r.len() {
        // A long run is a 0 or the trailing half cell, then idle: a
        // spurious 0 after a packet does not matter.
        let one = r[i].1 < half * 3 / 2;
        bits.push(one);
        i += if one { 2 } else { 1 };
    }
    bits
}

#[test]
fn usb_pd_messages() -> TestResult {
    use programs::{bmc, spdif, usb_pd};
    use usb_pd::{Packet, Sop};
    assert_eq!(usb_pd::crc32(b"123456789"), 0xCBF4_3926, "CRC-32 check value");
    let caps = [usb_pd::fixed_pdo(5000, 3000), usb_pd::fixed_pdo(9000, 3000)];
    assert_eq!(caps[0], 0x0001_912C);
    let source_caps = usb_pd::header(usb_pd::SOURCE_CAPABILITIES, 2, 0, true, true);
    let good_crc = usb_pd::header(usb_pd::GOOD_CRC, 0, 0, false, false);
    let request = usb_pd::header(usb_pd::REQUEST, 1, 1, false, false);
    let mut words = usb_pd::encode(Sop::Sop, source_caps, &caps);
    words.extend(usb_pd::encode(Sop::Sop, good_crc, &[]));
    words.extend(usb_pd::encode(Sop::SopPrime, request, &[usb_pd::request(2, 2000, 3000)]));
    words.extend(bmc::encode(&usb_pd::hard_reset_bits()));
    // Preambles to push the last bits out of the receiver.
    words.extend(bmc::encode(&[false; 64]));
    let (tx, rx) = (spdif::tx(), bmc::rx(8));
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        // Half bits of 8 clocks: 3.75 Mbit/s instead of 300 kbit/s.
        let pins = Pins { out_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 7, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 0, pins });
        loopback(&mut h);
        let line = record(&mut h, |chip| out_pin(chip, 0));
        feed(&mut h, 0, &words[..8], |_| {});
        h.enable(0b11);
        let mut got = Vec::new();
        feed(&mut h, 0, &words[8..], |h| drain(h, 1, &mut got));
        for _ in 0..10 {
            h.ticks(200);
            drain(&mut h, 1, &mut got);
        }
        let expected = [
            Packet::Message { sop: Sop::Sop, header: source_caps, objects: caps.to_vec() },
            Packet::Message { sop: Sop::Sop, header: good_crc, objects: vec![] },
            Packet::Message { sop: Sop::SopPrime, header: request, objects: vec![usb_pd::request(2, 2000, 3000)] },
            Packet::HardReset,
        ];
        assert_eq!(usb_pd::decode(&bmc::bits(&got)), expected, "bmc::rx");
        assert_eq!(usb_pd::decode(&bmc_bits(&line.borrow(), 8)), expected, "the line");
        // A flipped bit fails the CRC.
        let mut bits = usb_pd::packet_bits(Sop::Sop, source_caps, &caps);
        bits[64 + 20 + 30] ^= true;
        assert_eq!(usb_pd::decode(&bits), [Packet::Bad(Sop::Sop)]);
    })
}

#[test]
fn hx711_scale() -> TestResult {
    use programs::hx711;
    let values: [i32; 4] = [123_456, -1, 8_388_607, -8_388_608];
    for pulses in [hx711::CHANNEL_A_128, hx711::CHANNEL_A_64] {
        let program = hx711::read(pulses, 2, 2);
        let counts = Rc::new(RefCell::new(Vec::new()));
        let log = counts.clone();
        with_chip(|mut h| {
            h.load(&program);
            let pins = Pins { side_base: 9, in_base: 8, ..Pins::default() };
            h.configure(0, &program, SmSetup { clkdiv: 1, pins });
            // The chip: DOUT low when a conversion is ready, a bit out on
            // each rising PD_SCK, high again after the 25th pulse.
            let (mut sck, mut n, mut low_for, mut next, mut ready_at) = (false, 0usize, 0u64, 0usize, 200u64);
            let mut dout = true;
            h.external = Some(Box::new(move |chip, t| {
                let now = out_pin(chip, 1);
                if now && !sck {
                    n += 1;
                    if n <= 24 {
                        dout = values[next] >> (24 - n) & 1 == 1;
                    } else {
                        dout = true;
                    }
                }
                low_for = if now { 0 } else { low_for + 1 };
                if n >= 25 && low_for > 60 {
                    log.borrow_mut().push(n);
                    n = 0;
                    next += 1;
                    ready_at = t + 300;
                }
                if n == 0 && next < values.len() && t >= ready_at {
                    dout = false;
                }
                sck = now;
                drive(chip, 0, dout);
            }));
            h.enable(1);
            h.ticks(2500);
            let got: Vec<i32> = read_words(&mut h, 0, 4).into_iter().map(hx711::value).collect();
            assert_eq!(got, values);
        })?;
        assert_eq!(*counts.borrow(), [usize::from(pulses); 4]);
    }
    Ok(())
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

#[test]
fn crsf_rc_channels() -> TestResult {
    use programs::{crsf, uart};
    assert_eq!(crsf::crc8(b"123456789"), 0xBC, "CRC-8/DVB-S2 check value");
    let mut channels = [crsf::from_us(1500); 16];
    channels[0] = crsf::from_us(1000);
    channels[1] = crsf::from_us(2000);
    channels[2] = 172;
    channels[15] = 1811;
    assert_eq!([channels[0], channels[1]], [192, 1792]);
    let frame = crsf::rc_channels(&channels);
    assert_eq!(frame.len(), 26);
    let (tx, rx) = (uart::tx(8), uart::rx(8, 4));
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 0, pins });
        // 420,000 baud from 60 MHz: 17 + 219/256 clocks a step.
        let clkdiv = ferisc::config::clock_divider(60_000_000, crsf::STEP_HZ).unwrap();
        assert_eq!(clkdiv, 0x00DB_0010);
        for sm in 0..2 {
            h.set_clkdiv(sm, 16, 0xDB);
        }
        h.exec(0, instr!(set(pins, 1)));
        loopback(&mut h);
        let line = record(&mut h, |chip| out_pin(chip, 0));
        h.enable(0b11);
        let mut got = Vec::new();
        let words: Vec<u32> = frame.iter().map(|&b| u32::from(b)).collect();
        feed(&mut h, 0, &words, |h| drain(h, 1, &mut got));
        for _ in 0..40 {
            h.ticks(400);
            drain(&mut h, 1, &mut got);
        }
        let bytes: Vec<u8> = got.iter().map(|&w| (w >> 24) as u8).collect();
        assert_eq!(bytes, frame);
        let (kind, payload) = crsf::parse(&bytes).expect("a good frame");
        assert_eq!(kind, crsf::RC_CHANNELS_PACKED);
        assert_eq!(crsf::channels(payload), Some(channels));
        assert_eq!(h.read(reg::IRQ) >> 4 & 1, 0, "no framing error");
        // The rate: from the first start bit to the last, 25 frames of 10
        // bits of 60e6 / 420e3 = 142.86 clocks.
        let l = line.borrow();
        let mut starts = Vec::new();
        let mut i = 1;
        while i < l.len() {
            if l[i - 1] && !l[i] {
                starts.push(i);
                i += 1350; // into the stop bit
            } else {
                i += 1;
            }
        }
        assert_eq!(starts.len(), 26);
        let (first, last) = (starts[0], starts[25]);
        let per_bit = (last - first) as f64 / 250.0;
        assert!((per_bit - 142.857).abs() < 0.2, "{per_bit} clocks a bit");
    })
}

#[test]
fn quadrature_generator_into_counter() -> TestResult {
    use programs::{parallel, quadrature};
    let (generator, counter) = (parallel::out(2, 32), quadrature::counter());
    with_chip(|mut h| {
        h.load_into(0b01, &generator);
        h.load_into(0b10, &counter);
        h.configure(0, &generator, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, ..Pins::default() } });
        h.configure(1, &counter, SmSetup { clkdiv: 0, pins: Pins { in_base: 8, ..Pins::default() } });
        // A and B looped back from GPIO 8 and 9.
        h.external = Some(Box::new(|chip, _| {
            let (a, b) = (out_pin(chip, 0), out_pin(chip, 1));
            drive(chip, 0, a);
            drive(chip, 1, b);
        }));
        h.enable(0b11);
        let mut position = 0;
        for moves in [&[10][..], &[-3, 7], &[25], &[-40, 1]] {
            let words = quadrature::pattern(position, moves);
            position += moves.iter().sum::<i32>();
            feed(&mut h, 0, &words, |_| {});
            // 16 samples of 32 clocks a word.
            h.ticks(512 * words.len() + 200);
            h.write(reg::txf(1), 0);
            h.ticks(100);
            let count = h.read(reg::rxf(1));
            assert_eq!(quadrature::position(count), position);
        }
    })
}

/// A 93C46 in 16-bit organisation (read only): DI sampled on rising SK, DO
/// changes on rising SK; the start bit begins a command.
fn eeprom_93c46(memory: [u16; 64]) -> impl FnMut(&mut Chip<'_>, u64) {
    let (mut sk, mut bits, mut command, mut dout) = (false, 0usize, 0u32, true);
    move |chip, _| {
        let now = out_pin(chip, 1);
        if now && !sk {
            let di = out_pin(chip, 0);
            if bits == 0 && !di {
                // Leading zeros before the start bit.
            } else {
                bits += 1;
                if bits <= 9 {
                    command = command << 1 | u32::from(di);
                }
                if bits == 9 {
                    dout = false; // the dummy 0
                } else if bits > 9 && command >> 6 == 0b110 {
                    let data = memory[(command & 63) as usize];
                    let n = bits - 10;
                    dout = n < 16 && data >> (15 - n) & 1 == 1;
                    if n == 16 {
                        bits = 0;
                        command = 0;
                        dout = true;
                    }
                }
            }
        }
        sk = now;
        drive(chip, 0, dout);
    }
}

#[test]
fn microwire_eeprom_read() -> TestResult {
    use programs::{microwire, spi};
    assert_eq!(microwire::read(0x2A, 6) >> 23, 0b1_10_101010);
    assert_eq!(microwire::write_enable(6) >> 23, 0b1_00_110000);
    assert_eq!(microwire::write(5, 0xBEEF, 6) >> 7, 0b1_01_000101 << 16 | 0xBEEF);
    let memory: [u16; 64] = std::array::from_fn(|i| (i as u16).wrapping_mul(0x9E37) ^ 0x5A5A);
    let program = spi::master_mode(0, 3, 3, microwire::read_bits(6));
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.external = Some(Box::new(eeprom_93c46(memory)));
        h.enable(1);
        for address in [0u16, 0x2A, 63, 7] {
            h.write(reg::txf(0), microwire::read(address, 6));
            h.ticks(26 * 12 + 60);
            assert_eq!(microwire::data(h.read(reg::rxf(0))), memory[usize::from(address)], "address {address}");
        }
    })
}

#[test]
fn max31855_thermocouple() -> TestResult {
    use programs::{max31855, spi};
    use max31855::{Fault, Reading};
    // The datasheet's examples.
    let hot = Reading { quarter_degrees: 1600 * 4, internal_sixteenths: 127 * 16 };
    let cold = Reading { quarter_degrees: -250 * 4, internal_sixteenths: -55 * 16 };
    assert_eq!(max31855::encode(hot) >> 18, 0b01_1001_0000_0000);
    assert_eq!(max31855::encode(cold) >> 18, 0b11_1100_0001_1000);
    assert_eq!(max31855::encode(cold) >> 4 & 0xFFF, 0b1100_1001_0000);
    let open = 0x0001_0001;
    let words = [max31855::encode(hot), max31855::encode(cold), open];
    let program = spi::master_mode(0, 3, 3, 32);
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        // The chip: D31 out first, the next bit on each falling SCK.
        let (mut sck, mut n) = (false, 0usize);
        h.external = Some(Box::new(move |chip, _| {
            let now = out_pin(chip, 1);
            if !now && sck {
                n += 1;
            }
            sck = now;
            let w = words.get(n / 32).copied().unwrap_or(0);
            drive(chip, 0, w >> (31 - n % 32) & 1 == 1);
        }));
        h.enable(1);
        for _ in 0..3 {
            h.write(reg::txf(0), 0);
        }
        h.ticks(3 * 32 * 14 + 100);
        let got: Vec<_> = read_words(&mut h, 0, 3).into_iter().map(max31855::decode).collect();
        assert_eq!(got, [Ok(hot), Ok(cold), Err(Fault { short_vcc: false, short_gnd: false, open: true })]);
    })
}
