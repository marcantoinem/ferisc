//! Measuring and reading programs checked against sigrok. These programs
//! turn what they see on their pins into numbers (widths, periods, a bit
//! density, keys) or words (an encoder position, a display transfer).
//! Here sigrok-cli records the same pins and measures or decodes them with
//! its own decoders (`timing`, `pwm`, `parallel`, `spi`), and the
//! program's numbers must agree with sigrok's, not only with the test's
//! model of the device.

use crate::bench::*;

/// Times between edges of channel `ch` (`edge`: any, rising or falling),
/// in samples, as sigrok's `timing` decoder measures them.
fn sigrok_times(name: &str, samples: &[u16], ch: u8, edge: &str) -> Vec<usize> {
    let decoder = format!("timing:data={ch}:edge={edge}:format=samples");
    // The decoder also writes an average, with a unit: keep the plain counts.
    Sigrok::decode(name, samples, 1_000_000, &decoder, "timing").iter().filter_map(|t| t.parse().ok()).collect()
}

/// Input wave of `runs` (level, clocks) played on input GPIO 8.
fn play(h: &mut Harness<'_>, runs: &[(bool, usize)]) {
    let wave: Vec<bool> = runs.iter().flat_map(|&(l, n)| std::iter::repeat_n(l, n)).collect();
    let start = h.cycle();
    h.set_external(move |chip, cycle| {
        let i = ((cycle - start) as usize).min(wave.len() - 1);
        chip.drive(0, wave[i]);
    });
}

#[test]
fn pulse_high_width_vs_sigrok_timing() -> TestResult {
    let program = programs::pulse::high_width();
    let widths = [7usize, 10, 11, 23, 100, 257, 1001];
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(1, &program, SmSetup { clkdiv: 0, pins });
        let mut runs = vec![(false, 50)];
        for &w in &widths {
            runs.extend([(true, w), (false, 40)]);
        }
        let pin = h.capture(vec![Probe::input(0)]);
        h.enable(0b10);
        play(&mut h, &runs);
        h.ticks(2000 + 50 * widths.len());
        let got = h.read_words(1, widths.len());
        // sigrok: low, high, low, ... from the first rising edge.
        let times = sigrok_times("pulse_high_width", &pin.borrow(), 0, "any");
        let highs: Vec<usize> = times.iter().step_by(2).copied().collect();
        assert_eq!(highs, widths, "sigrok sees the pulses the pin got");
        for (&w, &n) in highs.iter().zip(&got) {
            let n = n as usize;
            assert!(2 * n + 2 >= w && 2 * n <= w + 1, "sigrok {w} clocks: {n} units");
        }
    })
}

#[test]
fn pulse_ranger_vs_sigrok_timing() -> TestResult {
    let program = programs::pulse::ranger(10);
    let echo = 3000u64;
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(2, &program, SmSetup { clkdiv: 1, pins });
        let (mut fell, mut last) = (None::<u64>, false);
        h.set_external(move |chip, cycle| {
            let t = chip.output(0);
            if last && !t {
                fell = Some(cycle);
            }
            last = t;
            chip.drive(0, fell.is_some_and(|f| cycle >= f + 500 && cycle < f + 500 + echo));
        });
        let pins = h.capture(vec![Probe::output(0), Probe::input(0)]);
        h.enable(0b100);
        h.write(Reg::txf(2), 0);
        h.ticks(5000);
        let n = h.read(Reg::rxf(2)) as usize;
        let trigger = sigrok_times("ranger_trigger", &pins.borrow(), 0, "any");
        let echo = sigrok_times("ranger_echo", &pins.borrow(), 1, "any");
        assert_eq!(trigger, [20], "a trigger of 10 steps of 2 clocks");
        assert_eq!(echo.len(), 1, "{echo:?}");
        // Units of 2 steps of 2 clocks.
        assert!((4 * n).abs_diff(echo[0]) <= 8, "sigrok echo {} clocks: {n} units", echo[0]);
    })
}

#[test]
fn pulse_levels_vs_sigrok_timing() -> TestResult {
    let program = programs::pulse::levels();
    // Eight words: the RX FIFO holds them all, so the program never waits
    // to push (a wait would shorten the next run it times).
    let lengths = [60usize, 9, 14, 31, 8, 50, 17, 300, 40];
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        let runs: Vec<(bool, usize)> = lengths.iter().enumerate().map(|(i, &n)| (i % 2 == 1, n)).collect();
        let pin = h.capture(vec![Probe::input(0)]);
        h.enable(1);
        play(&mut h, &runs);
        h.ticks(lengths.iter().sum::<usize>() + 50);
        let mut words = Vec::new();
        h.drain(0, &mut words);
        // sigrok times the runs between edges: every run but the first and
        // the last.
        let times = sigrok_times("pulse_levels", &pin.borrow(), 0, "any");
        assert_eq!(times, lengths[1..lengths.len() - 1], "sigrok sees the runs the pin got");
        // The program's first word is the first (low) run.
        for (i, (&t, &n)) in times.iter().zip(&words[1..]).enumerate() {
            let n = n as usize;
            let (lo, hi) = if i % 2 == 0 { (2 * n + 3, 2 * n + 5) } else { (2 * n + 4, 2 * n + 6) };
            assert!((lo..=hi).contains(&t), "run {i}: sigrok {t} clocks, program {n} units");
        }
        assert!(words.len() >= times.len() + 1, "{words:?}");
    })
}

#[test]
fn pulse_period_vs_sigrok_timing() -> TestResult {
    let program = programs::pulse::period();
    // Square-ish waves of changing period and duty cycle.
    let periods = [(30usize, 12usize), (64, 32), (101, 10), (40, 30), (500, 250), (77, 3)];
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        let mut runs = vec![(false, 40)];
        for &(p, high) in &periods {
            runs.extend([(true, high), (false, p - high)]);
        }
        runs.push((true, 20));
        let pin = h.capture(vec![Probe::input(0)]);
        h.enable(1);
        play(&mut h, &runs);
        let mut words = Vec::new();
        for _ in 0..20 {
            h.ticks(100);
            h.drain(0, &mut words);
        }
        let times = sigrok_times("pulse_period", &pin.borrow(), 0, "rising");
        let expected: Vec<usize> = periods.iter().map(|p| p.0).collect();
        assert_eq!(times, expected, "sigrok: rising edge to rising edge");
        assert_eq!(words.len(), times.len(), "{words:?}");
        for (&t, &n) in times.iter().zip(&words) {
            assert!((2 * n as usize + 6).abs_diff(t) <= 1, "sigrok {t} clocks, program {n} units");
        }
    })
}

#[test]
fn sigma_delta_vs_sigrok_duty_cycle() -> TestResult {
    use programs::sensing;
    // The model of sensors.rs: a comparator on an RC fed by the input and
    // by the feedback output GPIO 8.
    let program = sensing::sigma_delta();
    for vin in [0.25f64, 0.7] {
        Harness::with_chip(|mut h| {
            h.load(&program);
            h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, in_base: 8, ..Pins::default() } });
            let mut vc = 0.5f64;
            h.set_external(move |chip, _| {
                let fb = if chip.output(0) { 1.0 } else { 0.0 };
                vc += 0.002 * ((vin - vc) + (fb - vc));
                chip.drive(0, vc > 0.5);
            });
            let pin = h.capture(vec![Probe::input(0)]);
            h.enable(1);
            let mut words = Vec::new();
            for _ in 0..24 {
                h.ticks(200);
                h.drain(0, &mut words);
            }
            words.drain(..8);
            let ones: u32 = words.iter().map(|w| w.count_ones()).sum();
            let density = f64::from(ones) / (32.0 * words.len() as f64);
            // sigrok: time high over the whole time, from the first edge,
            // skipping the first third (the loop settles).
            let times = sigrok_times("sigma_delta", &pin.borrow(), 0, "any");
            let first_rising = pin.borrow().iter().position(|&s| s & 1 == 1).expect("comparator toggles");
            let skip = times.len() / 3 & !1;
            let high: usize = times[skip..].iter().step_by(2).sum();
            let total: usize = times[skip..].iter().sum();
            let measured = high as f64 / total as f64;
            assert!(first_rising < 400);
            assert!((measured - vin).abs() < 0.03, "vin {vin}: sigrok duty {measured}");
            assert!((density - measured).abs() < 0.03, "program density {density}, sigrok duty {measured}");
        })?;
    }
    Ok(())
}

#[test]
fn touch_vs_sigrok_timing() -> TestResult {
    use programs::sensing;
    // The electrode model of sensors.rs. sigrok records the pad (driven by
    // the chip or not, and its level as the input reads it) and times the
    // released-and-still-high part: the discharge the program measures.
    let program = sensing::touch();
    for tau in [100.0f64, 140.0] {
        Harness::with_chip(|mut h| {
            h.load(&program);
            h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { set_base: 0, jmp_pin: 0, ..Pins::default() } });
            let mut v = 0.0f64;
            h.set_external(move |chip, _| {
                if chip.uio_oe & 1 == 1 {
                    v = if chip.uio_out & 1 == 1 { 1.0 } else { 0.0 };
                } else {
                    v -= v / tau;
                }
                chip.uio_in = (chip.uio_in & !1) | u8::from(v > 0.5);
            });
            let released_high: Probe = Probe::new(|chip| chip.uio_oe & 1 == 0 && chip.uio_in & 1 == 1);
            let pad = h.capture(vec![released_high]);
            h.enable(1);
            let mut got = Vec::new();
            for _ in 0..3 {
                h.write(Reg::txf(0), 0);
                h.ticks(400);
                got.push(h.read(Reg::rxf(0)) as usize);
            }
            let times = sigrok_times(&format!("touch_{tau}"), &pad.borrow(), 0, "any");
            let highs: Vec<usize> = times.iter().step_by(2).copied().collect();
            assert_eq!(highs.len(), 3, "three discharges: {times:?}");
            for (&t, &n) in highs.iter().zip(&got) {
                assert!((2 * n).abs_diff(t) <= 6, "tau {tau}: sigrok {t} clocks, program {n} units");
            }
        })?;
    }
    Ok(())
}

#[test]
fn keypad_vs_sigrok_parallel() -> TestResult {
    use programs::sensing;
    // The 4x4 matrix of sensors.rs. sigrok's `parallel` decoder reads the
    // pads as one 8-bit word at every change: rows (pulled up, low when
    // the chip drives them low) on bits 0 to 3, columns on bits 4 to 7.
    let program = sensing::keypad(4, 4, 4);
    let keys = [(1u8, 2u8), (3, 0)];
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { set_base: 0, in_base: 8, ..Pins::default() } });
        h.set_external(move |chip, _| {
            let mut cols = 15u8;
            for &(r, c) in &keys {
                if chip.uio_oe >> r & 1 == 1 && chip.uio_out >> r & 1 == 0 {
                    cols &= !(1 << c);
                }
            }
            chip.ui_in = (chip.ui_in & !(15 << 3)) | cols << 3;
        });
        let mut probes: Vec<Probe> = (0..4).map(|r| -> Probe { Probe::new(move |chip: &Chip<'_>| !(chip.uio_oe >> r & 1 == 1 && chip.uio_out >> r & 1 == 0)) }).collect();
        probes.extend((0..4).map(Probe::input));
        let pads = h.capture(probes);
        h.enable(1);
        h.write(Reg::txf(0), 0);
        h.ticks(100);
        let word = h.read(Reg::rxf(0));
        // One more sample after the scan: the decoder writes a word when
        // the next one starts.
        let mut samples = pads.borrow().clone();
        samples.push(0xFF);
        let got = Sigrok::decode("keypad", &samples, 1_000_000, "parallel:d0=0:d1=1:d2=2:d3=3:d4=4:d5=5:d6=6:d7=7", "parallel=item");
        // The settled word of each row scan: the last one before the rows
        // change (the columns follow the rows a few clocks later).
        let words: Vec<u8> = got.iter().map(|w| u8::from_str_radix(w, 16).expect("hex word")).collect();
        let mut seen = Vec::new();
        for (i, &w) in words.iter().enumerate() {
            let (rows, cols) = (w & 15, w >> 4);
            let settled = words.get(i + 1).is_none_or(|n| n & 15 != rows);
            if settled && rows.count_ones() == 3 {
                let r = (!rows & 15).trailing_zeros() as u8;
                seen.extend((0..4).filter(|c| cols >> c & 1 == 0).map(|c| (r, c)));
            }
        }
        seen.sort();
        let mut pressed = sensing::pressed(word, 4, 4);
        pressed.sort();
        assert_eq!(seen, pressed, "sigrok words {got:?}");
        assert_eq!(pressed.len(), 2);
    })
}

#[test]
fn i8080_vs_sigrok_parallel() -> TestResult {
    use programs::parallel;
    // D0 to D7 on GPIO 0 to 7, D/C on GPIO 8, /WR on GPIO 9; sigrok's
    // `parallel` decoder latches D0 to D7 and D/C on the rising edge of /WR.
    let program = parallel::i8080();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 0, side_base: 9, ..Pins::default() } });
        let mut probes: Vec<Probe> = (0..8).map(|b| -> Probe { Probe::new(move |chip: &Chip<'_>| chip.uio_out >> b & 1 == 1) }).collect();
        probes.extend([Probe::output(0), Probe::output(1)]);
        let bus = h.capture(probes);
        h.enable(1);
        let transfers = [(false, 0x2Au8), (true, 0x00), (true, 0x12), (true, 0x00), (true, 0xEF), (false, 0x2C), (true, 0xA5), (true, 0xA5), (true, 0x5A)];
        for &(dc, b) in &transfers {
            h.write(Reg::txf(0), if dc { parallel::data(b) } else { parallel::command(b) });
        }
        h.ticks(150);
        // /WR is low from reset until the program starts: skip that edge.
        let mut samples = bus.borrow().clone();
        let start = samples.iter().position(|s| s >> 9 & 1 == 1).expect("/WR goes high");
        samples.drain(..start);
        // Two decoder runs: this sigrok's `parallel` fails on words wider
        // than 8 bits (it writes each word as one byte of binary output).
        let data = Sigrok::decode("i8080_data", &samples, 1_000_000, "parallel:clk=9:d0=0:d1=1:d2=2:d3=3:d4=4:d5=5:d6=6:d7=7:clock_edge=rising", "parallel=item");
        let dc = Sigrok::decode("i8080_dc", &samples, 1_000_000, "parallel:clk=9:d0=8:clock_edge=rising", "parallel=item");
        let got: Vec<(bool, u8)> = dc.iter().zip(&data).map(|(c, d)| (c.trim_start_matches('0') == "1", u8::from_str_radix(d, 16).expect("hex word"))).collect();
        let expected = transfers.to_vec();
        assert_eq!(got, expected);
    })
}

#[test]
fn logic_analyser_trace_vs_sigrok_uart() -> TestResult {
    use programs::{parallel, uart};
    // uart::tx (SM0) sends text on GPIO 8, looped back to input GPIO 8;
    // parallel::capture (SM1) samples that input 8 times a bit. The samples
    // the chip returns are written as a capture file and sigrok's `uart`
    // decoder reads the text in them.
    let text = b"ferisc logic analyser";
    let (tx, cap) = (uart::tx(16), parallel::capture(1, 2, None));
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &cap);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        // 16 clocks a step: 256 clocks a bit, a sample every 32 clocks.
        h.configure(0, &tx, SmSetup { clkdiv: 15, pins });
        h.configure(1, &cap, SmSetup { clkdiv: 15, pins });
        h.exec(0, instr!(set(pins, 1)));
        h.loop_back();
        h.enable(0b11);
        let mut samples: Vec<u16> = Vec::new();
        let take = |h: &mut Harness<'_>, samples: &mut Vec<u16>| {
            while h.read(Reg::FSTAT) >> 9 & 1 == 0 {
                let w = h.read(Reg::rxf(1));
                samples.extend((0..32).map(|i| (w >> i & 1) as u16));
            }
        };
        let words: Vec<u32> = text.iter().map(|&b| u32::from(b)).collect();
        h.feed(0, &words, |h| take(h, &mut samples));
        for _ in 0..40 {
            h.ticks(1000);
            take(&mut h, &mut samples);
        }
        let got = Sigrok::decode("capture_uart", &samples, 8 * 9600, "uart:rx=0:baudrate=9600", "uart=rx-data");
        let expected: Vec<String> = text.iter().map(|b| format!("{b:02X}")).collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn ssi_vs_sigrok_spi() -> TestResult {
    use programs::ssi;
    // The 13-bit Gray code encoder of sensors.rs. sigrok's `spi` decoder
    // (no chip select, CLK idle high, mode 2) reads DATA on each falling
    // edge of CLK, MSB first, 14 bits a frame: the first falling edge only
    // latches the position (DATA still high), the next 13 carry the Gray
    // code.
    let program = ssi::read(13, 3);
    let positions = [0u32, 1, 4095, 8191, 5000, 1234];
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { side_base: 8, in_base: 8, ..Pins::default() } });
        let (mut clk, mut latched, mut index, mut next) = (false, None::<u32>, 0usize, 0usize);
        let mut high_since: Option<u64> = None;
        let list = positions;
        h.set_external(move |chip, cycle| {
            let now = chip.output(0);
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
            chip.drive(0, data);
            clk = now;
        });
        let pins = h.capture(vec![Probe::output(0), Probe::input(0)]);
        h.enable(1);
        let mut got = Vec::new();
        for _ in positions {
            h.write(Reg::txf(0), 0);
            h.ticks(14 * 12 + 300);
            got.push(h.read(Reg::rxf(0)));
        }
        let wire = Sigrok::decode("ssi_spi", &pins.borrow(), 1_000_000, "spi:clk=0:miso=1:cpol=1:cpha=0:wordsize=14", "spi=miso-data");
        let wire: Vec<u32> = wire.iter().map(|w| u32::from_str_radix(w, 16).expect("hex word")).collect();
        assert!(wire.iter().all(|w| w >> 13 == 1), "DATA high at the latching edge: {wire:?}");
        let wire: Vec<u32> = wire.iter().map(|w| w & 0x1FFF).collect();
        assert_eq!(wire, got, "sigrok's words against the program's");
        assert_eq!(got.iter().map(|&g| ssi::gray_to_binary(g)).collect::<Vec<_>>(), positions);
    })
}
