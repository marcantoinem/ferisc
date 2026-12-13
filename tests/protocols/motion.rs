//! Motion, timing and instruments: the programs of this family in
//! [docs/programs.md](../../docs/programs.md), on the whole chip.

use crate::common::*;

#[test]
fn quadrature_counts_both_ways() -> TestResult {
    use ferisc::programs::quadrature;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = quadrature::counter();
    h.load(&program);
    h.configure(
        2,
        &program,
        SmSetup {
            clkdiv: 0,
            pins: Pins {
                in_base: 8,
                ..Pins::default()
            },
        },
    );
    // (B, A) on GPIO 9 and 8, from a list of states held for `dwell` clocks.
    let states = Rc::new(RefCell::new(Vec::<u8>::new()));
    let feed = states.clone();
    let mut current = 0u8;
    let mut held = 0u32;
    h.external = Some(Box::new(move |chip, _| {
        held += 1;
        if held >= 40 {
            held = 0;
            let mut queue = feed.borrow_mut();
            if !queue.is_empty() {
                current = queue.remove(0);
            }
        }
        chip.ui_in = (chip.ui_in & !0b1_1000) | current << 3;
    }));
    h.enable(0b100);
    const FORWARD: [u8; 4] = [0b01, 0b11, 0b10, 0b00];
    let mut position = 0i64;
    let mut state_index = 3usize; // at 00
    let count = |h: &mut Harness<'_>| {
        queue(h, 2, 0);
        quadrature::position(receive(h, 2))
    };
    let steps = |forward: bool, n: usize, state_index: &mut usize| {
        let mut list = Vec::new();
        for _ in 0..n {
            *state_index = if forward {
                (*state_index + 1) % 4
            } else {
                (*state_index + 3) % 4
            };
            list.push(FORWARD[*state_index]);
        }
        states.borrow_mut().extend(list);
    };
    assert_eq!(count(&mut h), 0);
    for (forward, n) in [
        (true, 37usize),
        (false, 1),
        (false, 2),
        (false, 47),
        (true, 3),
        (false, 1),
    ] {
        steps(forward, n, &mut state_index);
        h.ticks(n * 40 + 200);
        position += if forward { n as i64 } else { -(n as i64) };
        assert_eq!(
            i64::from(count(&mut h)),
            position,
            "after {n} steps forward={forward}"
        );
    }
    // A jump of two states (a missed step) counts nothing.
    let jump = FORWARD[(state_index + 2) % 4];
    states.borrow_mut().push(jump);
    h.ticks(200);
    assert_eq!(i64::from(count(&mut h)), position);
    // A restart sets the program up again: position 0.
    h.restart(0b100, 0b100);
    assert_eq!(count(&mut h), 0);
    Ok(())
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
        let pwm_line = capture(&mut h, vec![output(0)]);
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
        // sigrok's duty cycles, once each level has settled (a level is
        // taken at the end of a period, so one period in between mixes the
        // old and the new level; above the period the line stays low and
        // sigrok sees no period).
        let got = sigrok("pwm", &pwm_line.borrow(), 1_000_000, "pwm:data=0", "pwm=duty-cycle");
        let mut settled: Vec<String> = Vec::new();
        for w in got.windows(3) {
            if w[0] == w[1] && w[1] == w[2] && settled.last() != Some(&w[0]) {
                settled.push(w[0].clone());
            }
        }
        let duty = |level: u32| format!("{:.6}%", 100.0 * f64::from(4 * level + 6) / f64::from(4 * p + 8));
        assert_eq!(settled, [duty(5), duty(0), duty(p), duty(13)]);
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
        let clk = capture(&mut h, vec![output(0), output(1)]);
        h.enable(0b11);
        h.write(reg::txf(1), 4);
        h.ticks(200);
        h.write(reg::txf(1), 0);
        h.ticks(100);
        // High 2 steps, low 3, 2 clocks a step: sigrok sees a 40 % duty
        // cycle and a 10-sample period throughout.
        let got = sigrok("clock_square", &clk.borrow(), 1_000_000, "pwm:data=0", "pwm=duty-cycle:period");
        assert!(got.len() > 20, "{got:?}");
        assert!(got.chunks(2).all(|c| c == ["40.000000%", "10.0 μs"]), "{got:?}");
        let got = sigrok("clock_burst", &clk.borrow(), 1_000_000, "pwm:data=1", "pwm=duty-cycle:period");
        // Bursts of 3 steps high, 4 low (1 clock a step): 3/7 within a
        // burst; the fifth pulse runs into the gap before the next burst.
        assert_eq!(&got[..8], ["42.857143%", "7.0 μs"].repeat(4), "{got:?}");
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

#[test]
fn xy2_100_galvo_frames() -> TestResult {
    use programs::xy2;
    // CLOCK on GPIO 8 (side-set), SYNC, X, Y on GPIO 9 to 11: 2 MHz.
    let program = xy2::tx(15);
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { out_base: 9, side_base: 8, ..Pins::default() } });
        let lines = record(&mut h, |chip| chip.uo_out & 1 == 1);
        let pads = capture(&mut h, (0..4).map(output).collect());
        // The scanner reads SYNC, X and Y as CLOCK falls.
        let frames = Rc::new(RefCell::new(Vec::new()));
        let sink = frames.clone();
        let (mut clock, mut bits): (bool, Vec<(bool, bool, bool)>) = (false, Vec::new());
        h.external = Some(Box::new(move |chip, _| {
            let c = out_pin(chip, 0);
            if clock && !c {
                bits.push((out_pin(chip, 1), out_pin(chip, 2), out_pin(chip, 3)));
                if !bits[bits.len() - 1].0 {
                    sink.borrow_mut().push(std::mem::take(&mut bits));
                }
            }
            clock = c;
        }));
        let positions = [(0x8000u16, 0x8000u16), (0x0001, 0xFFFF), (0x1234, 0xABCD)];
        let words: Vec<u32> = positions.iter().flat_map(|&(x, y)| xy2::frame(x, y)).collect();
        h.write_burst(reg::txf(0), &words);
        h.enable(0b01);
        h.ticks(3 * 20 * 30 + 200);
        let frames = frames.borrow();
        assert_eq!(frames.len(), 3);
        for (frame, &(x, y)) in frames.iter().zip(&positions) {
            assert_eq!(frame.len(), 20, "19 bits with SYNC high, the parity bit with SYNC low");
            let channel = |pick: fn(&(bool, bool, bool)) -> bool| frame.iter().map(pick).collect::<Vec<bool>>();
            assert_eq!(channel(|b| b.1), xy2::bits(x));
            assert_eq!(channel(|b| b.2), xy2::bits(y));
            for ch in [channel(|b| b.1), channel(|b| b.2)] {
                assert_eq!(ch[..3], [false, false, true], "control bits");
                assert_eq!(ch.iter().filter(|&&b| b).count() % 2, 0, "even parity");
            }
        }
        // CLOCK: 15 clocks high, 15 low while frames go out.
        let r = runs(&lines.borrow());
        assert!(r[1..r.len() - 1].iter().all(|&(_, n)| n == 15), "{:?}", &r[..6]);
        // sigrok's XY2-100 decoder on each axis.
        for (name, data) in [("xy2_x", 2), ("xy2_y", 3)] {
            let got = sigrok(name, &pads.borrow(), 60_000_000, &format!("xy2-100:clk=0:sync=1:data={data}"), "xy2-100=position:parity:warning");
            let expected: Vec<String> = positions
                .iter()
                .flat_map(|&(x, y)| ["OK".to_string(), (if data == 2 { x } else { y } as i16).to_string()])
                .collect();
            assert_eq!(got, expected, "{name}: parity, then the signed position");
        }
    })
}
