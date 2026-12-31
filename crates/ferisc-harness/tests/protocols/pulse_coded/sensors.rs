//! 1-Wire, DHT22, Wiegand and SENT.

use crate::bench::*;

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
fn onewire_read_rom() -> TestResult {
    use ferisc::programs::onewire;
    const US: u64 = 60; // clocks per microsecond
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    let mut rom = vec![0x28, 0xFF, 0x4C, 0x8A, 0x10, 0x16, 0x03];
    rom.push(Crc::one_wire(&rom));
    let rom_bits = BitOrder::LsbFirst.to_bits(&rom);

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
    h.set_external(move |chip, cycle| {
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
    });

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

    h.queue(1, onewire::reset());
    h.queue(1, onewire::byte(0x33));
    let mut replies = vec![h.receive(1), h.receive(1)];
    for _ in 0..8 {
        h.queue(1, onewire::byte(0xFF));
        replies.push(h.receive(1));
    }
    assert_eq!(replies[0], 0, "presence pulse");
    assert_eq!(replies[1], 0x33, "the command reads back");
    let got: Vec<u8> = replies[2..].iter().map(|&w| w as u8).collect();
    assert_eq!(got, rom);
    assert_eq!(Crc::one_wire(&got), 0, "the ROM passes its CRC");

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
    h.queue(1, onewire::reset());
    assert_eq!(h.receive(1), 1, "no presence pulse");
    Ok(())
}

#[test]
fn wiegand_frames() -> TestResult {
    use programs::wiegand;
    let frames = [wiegand::h10301(42, 12345), wiegand::h10301(255, 0), wiegand::h10301(1, 0xFFFF)];
    assert_eq!(wiegand::h10301(42, 12345) >> 1 & 0xFF_FFFF, 42 << 16 | 12345);
    let tx = wiegand::tx(26, 5, 0);
    let rx = wiegand::rx(26);
    Harness::with_chip(|mut h| {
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
        h.set_external(move |chip, _| {
            let d = (chip.output(0), chip.output(1));
            chip.drive(0, d.0);
            chip.drive(1, d.1);
            if last == (true, true) && d != last {
                assert!(d.0 != d.1, "one line at a time");
                sink.borrow_mut().push(!d.1);
            }
            last = d;
        });
        let wire = h.capture(vec![Probe::output(0), Probe::output(1)]);
        for f in frames {
            h.write(Reg::txf(0), f << 6);
        }
        h.enable(0b11);
        h.ticks(3 * 26 * 200 + 500);
        let bits: Vec<bool> = frames.iter().flat_map(|&f| (0..26).rev().map(move |i| f >> i & 1 == 1)).collect();
        assert_eq!(*pulses.borrow(), bits, "pulses on the wire");
        assert_eq!(h.read_words(1, 3), frames, "frames received");
        // The receiver and sigrok's Wiegand decoder read the same bits.
        let got = Sigrok::decode("wiegand_rx", &wire.borrow(), 136_000, "wiegand:d0=0:d1=1:bitwidth_ms=1", "wiegand=bit");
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
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 0, in_base: 0, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 59, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        h.set_external(dht_sensor(bytes, 60, 60 * 900));
        let lines = h.capture(vec![Probe::line(0)]);
        h.enable(1);
        h.write(Reg::txf(0), 0);
        h.ticks(60 * (1100 + 200 + 40 * 130 + 200));
        // The whole exchange (start, response, 40 bits) as sigrok reads it.
        let got = Sigrok::decode("dht22", &lines.borrow(), 60_000_000, "am230x:sda=0", "am230x=start:response:humidity:temperature:checksum:end");
        let expected = ["Start", "Response", "Humidity: 65.3 %", "Temperature: -10.1 °C", "Checksum: OK", "End"];
        assert_eq!(got, expected);
        let words = h.read_words(0, 2);
        let got = dht::decode([words[0], words[1]]).expect("checksum");
        assert_eq!(got, bytes);
        assert_eq!(dht::dht22_temperature(got), -101);
        assert_eq!(u16::from(got[0]) << 8 | u16::from(got[1]), 653);
        assert_eq!(dht::decode([words[0] ^ 1, words[1]]), None, "a bad checksum");
    })
}

#[test]
fn sent_frames() -> TestResult {
    use programs::sent;
    let frames = [[0u8, 1, 2, 3, 4, 5, 6, 7], [3, 15, 0, 15, 0, 9, 12, 5]];
    let program = sent::tx();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = h.record(|chip| chip.output(0));
        for f in frames {
            h.write(Reg::txf(0), sent::frame(f));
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
