//! Sensors and converters: the programs of this family in
//! [docs/programs.md](../../docs/programs.md), on the whole chip.

use crate::common::*;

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
        let lines = capture(&mut h, vec![output(1), input(0)]);
        h.enable(1);
        for _ in 0..3 {
            h.write(reg::txf(0), 0);
        }
        h.ticks(3 * 32 * 14 + 100);
        let got: Vec<_> = read_words(&mut h, 0, 3).into_iter().map(max31855::decode).collect();
        assert_eq!(got, [Ok(hot), Ok(cold), Err(Fault { short_vcc: false, short_gnd: false, open: true })]);
        // The words on MISO, as sigrok's SPI decoder reads them.
        let s = sigrok("max31855", &lines.borrow(), 1_000_000, "spi:clk=0:miso=1:wordsize=32", "spi=miso-data");
        assert_eq!(s, words.map(|w| format!("{w:X}")));
    })
}

#[test]
fn max6675_thermocouple() -> TestResult {
    use programs::{max6675, spi};
    let words = [max6675::encode(Some(4 * 25 + 1)), max6675::encode(Some(4 * 1023)), max6675::encode(None)];
    let program = spi::master_mode(0, 3, 3, 16);
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        // The chip: D15 out first, the next bit on each falling SCK.
        let (mut sck, mut n) = (false, 0usize);
        h.external = Some(Box::new(move |chip, _| {
            let now = out_pin(chip, 1);
            if !now && sck {
                n += 1;
            }
            sck = now;
            let w = words.get(n / 16).copied().unwrap_or(0);
            drive(chip, 0, w >> (15 - n % 16) & 1 == 1);
        }));
        let pads = capture(&mut h, vec![output(1), input(0)]);
        h.enable(1);
        for _ in 0..3 {
            h.write(reg::txf(0), 0);
        }
        h.ticks(3 * 16 * 14 + 100);
        let got = sigrok("max6675", &pads.borrow(), 60_000_000, "spi:clk=0:miso=1:wordsize=16", "spi=miso-data");
        assert_eq!(got, ["328", "7FE0", "04"], "101 and 4092 quarter degrees, open input");
        let got: Vec<_> = read_words(&mut h, 0, 3).into_iter().map(max6675::quarter_degrees).collect();
        assert_eq!(got, [Some(101), Some(4092), None], "25.25 C, 1023 C, open thermocouple");
    })
}
