//! Remote control: DCC, DALI, DShot, CEC, PPM, Morse and Joybus.

use crate::bench::*;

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
fn dcc_packets() -> TestResult {
    use programs::dcc;
    // Locomotive 3, speed step forward 6; then an idle packet.
    let bits = [dcc::packet(&[0x03, 0x66]), dcc::packet(&[0xFF, 0x00])].concat();
    let words = dcc::pack(&bits);
    let program = dcc::tx();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = lines.clone();
        h.set_monitor(move |chip, _| sink.borrow_mut().push((chip.output(0), chip.output(1))));
        for &w in &words {
            h.write(Reg::txf(0), w);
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
    Harness::with_chip(|mut h| {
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
        h.set_external(|chip, _| {
            let (a, b) = (chip.output(0), chip.output(1));
            chip.drive(0, a);
            chip.drive(1, b);
        });
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = lines.clone();
        h.set_monitor(move |chip, _| sink.borrow_mut().push((chip.output(0), chip.output(1))));
        let wire = h.capture(vec![Probe::output(0)]);
        h.enable(0b1111);
        h.ticks(50);
        for &w in &forward {
            h.write(Reg::txf(0), w);
        }
        for &w in &backward {
            h.write(Reg::txf(2), w);
        }
        h.ticks(4 * 2 * 16 * 19 + 400);
        let l = lines.borrow().clone();
        let a: Vec<bool> = l.iter().map(|x| x.0).collect();
        let b: Vec<bool> = l.iter().map(|x| x.1).collect();
        let expected16: Vec<u32> = forward.iter().map(|w| w >> 16).collect();
        let expected8: Vec<u32> = backward.iter().map(|w| w >> 24).collect();
        assert_eq!(dali_frames(&a, 16, 16), expected16, "forward frames on the wire");
        assert_eq!(dali_frames(&b, 16, 8), expected8, "backward frames on the wire");
        assert_eq!(h.read_words(1, 4), expected16, "forward frames received");
        assert_eq!(h.read_words(3, 3), expected8, "backward frames received");
        assert_eq!(expected16[0], 0x0AFE, "DAPC 254 to short address 5");
        assert_eq!(expected16[1], 0x8705, "RECALL MAX LEVEL (command 5) to group 3");
        // The forward frames that SM1 received, as sigrok's DALI decoder
        // reads them (half bits of 16 clocks: 1200 baud).
        let got = Sigrok::decode("dali_rx", &wire.borrow(), 38_400, "dali:dali=0", "dali=raw");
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
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, ..Pins::default() } });
        let line = h.record(|chip| chip.output(0));
        h.enable(1);
        for f in frames {
            h.write(Reg::txf(0), f);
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
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { set_base: 0, out_base: 0, in_base: 0, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let (mut line, mut fell, mut bit) = (true, None::<u64>, 0usize);
        let (mut byte, mut eom, mut ours, mut started) = (0u8, false, false, false);
        let mut message: Vec<u8> = Vec::new();
        let mut ack_until = 0u64;
        h.set_external(move |chip, cycle| {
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
        });
        h.enable(1);
        // Image View On from a player (4) to the TV (0), then a poll of
        // address 5, which nobody acknowledges.
        let mut words = cec::message(4, 0, &[0x04]);
        words.extend(cec::message(4, 5, &[]));
        for &w in &words {
            h.write(Reg::txf(0), w);
        }
        h.ticks((STEP as usize) * (2 * 90 + 3 * 52 * 10) + 200);
        let got: Vec<(u8, bool, bool)> = h.read_words(0, 3).iter().map(|&w| cec::received(w)).collect();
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
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &counter);
        let pins = Pins { set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins });
        h.configure(1, &counter, SmSetup { clkdiv: 0, pins });
        h.exec(0, instr!(set(pins, 1)));
        h.loop_back();
        let line = h.record(|chip| chip.output(0));
        h.feed(0, &words[..8], |_| {});
        h.enable(0b11);
        let mut periods = Vec::new();
        h.feed(0, &words[8..], |h| h.drain(1, &mut periods));
        for _ in 0..12 {
            h.ticks(200);
            h.drain(1, &mut periods);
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
fn morse_code_keying() -> TestResult {
    use programs::morse;
    Harness::with_chip(|mut h| {
        let text = "CQ DE FERISC 73";
        let key = h.capture(vec![Probe::output(0)]);
        let runs = crate::infrared::key_line(&mut h, &morse::words(text), 64);
        assert_eq!(morse::decode(&runs, 64), text);
        // sigrok's morse decoder, a 100 ms unit (64 clocks).
        let got = Sigrok::decode("morse", &key.borrow(), 640, "morse:data=0:timeunit=0.1", "morse=word");
        assert_eq!(got, ["cq", "de", "ferisc", "73"]);
        // SOS: three dots, three dashes, three dots.
        let sos: String = morse::encode("SOS").iter().map(|&on| if on { '#' } else { '_' }).collect();
        assert_eq!(sos, "#_#_#___###_###_###___#_#_#");
    })
}

#[test]
fn n64_and_gamecube_controllers() -> TestResult {
    use programs::joybus;
    // The line on GPIO 0; steps of 0.5 us (CLKDIV 29): a us is 60 clocks.
    let program = joybus::host();
    let pad = Rc::new(RefCell::new(JoybusPad::new(60)));
    let model = pad.clone();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 29, pins: Pins { out_base: 0, set_base: 0, in_base: 0, ..Pins::default() } });
        h.set_external(move |chip, cycle| model.borrow_mut().clock(chip, cycle));
        h.enable(0b01);
        for (command, bits, bytes) in [joybus::N64_INFO, joybus::N64_STATE, joybus::GAMECUBE_POLL] {
            for w in joybus::command(command, bits, bytes) {
                h.write(Reg::txf(0), w);
            }
            let answer: Vec<u8> = (0..bytes).map(|_| h.receive(0) as u8).collect();
            assert_eq!(answer, JoybusPad::answer(command), "answer to {command:x}");
        }
        assert_eq!(pad.borrow().commands(), [0x00, 0x01, 0x40_0300]);
    })
}
