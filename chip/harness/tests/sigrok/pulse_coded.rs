//! Single-wire and pulse-coded devices.

use crate::bench::*;

#[test]
fn ws2812_and_sk6812() -> TestResult {
    use programs::ws2812;
    let colours = [(0xFF, 0x00, 0x80), (0x12, 0x34, 0x56), (0x00, 0x00, 0x01)];
    for rgbw in [false, true] {
        let program = if rgbw { ws2812::tx_rgbw(3, 4, 3) } else { ws2812::tx(3, 4, 3) };
        Harness::with_chip(|mut h| {
            h.load(&program);
            // 8 clocks a step, 80 a bit: 1.25 us at 64 MHz.
            h.configure(0, &program, SmSetup { clkdiv: 7, pins: Pins { side_base: 8, ..Pins::default() } });
            let line = h.capture(vec![Probe::output(0)]);
            for (i, &(r, g, b)) in colours.iter().enumerate() {
                h.write(Reg::txf(0), if rgbw { ws2812::rgbw(r, g, b, i as u8 + 1) } else { ws2812::rgb(r, g, b) });
            }
            h.enable(1);
            h.ticks(3 * 32 * 80 + 4000);
            let decoder = if rgbw { "rgb_led_ws281x:din=0:wireorder=RGBW:textorder=wire" } else { "rgb_led_ws281x:din=0" };
            let got = Sigrok::decode(if rgbw { "sk6812" } else { "ws2812" }, &line.borrow(), 64_000_000, decoder, "rgb_led_ws281x=rgb");
            // In wire order for RGBW: green, red, blue, white.
            let expected: Vec<String> = colours
                .iter()
                .enumerate()
                .map(|(i, &(r, g, b))| if rgbw { format!("#{g:02x}{r:02x}{b:02x}{:02x}", i + 1) } else { format!("#{r:02x}{g:02x}{b:02x}") })
                .collect();
            assert_eq!(got, expected);
        })?;
    }
    Ok(())
}

#[test]
fn wiegand() -> TestResult {
    use programs::wiegand;
    let tx = wiegand::tx(26, 5, 0);
    let frames = [wiegand::h10301(42, 12345), wiegand::h10301(1, 0xFFFF)];
    Harness::with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 3, pins: Pins { set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 3)));
        let lines = h.capture(vec![Probe::output(0), Probe::output(1)]);
        h.enable(1);
        for f in frames {
            h.write(Reg::txf(0), f << 6);
            h.ticks(26 * 136 + 2000);
        }
        // A bit every 136 clocks: 1 ms bits at 136,000 samples/s.
        let got = Sigrok::decode("wiegand", &lines.borrow(), 136_000, "wiegand:d0=0:d1=1:bitwidth_ms=1", "wiegand=bit");
        let expected: Vec<String> = frames.iter().flat_map(|f| (0..26).rev().map(move |i| (f >> i & 1).to_string())).collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn infrared_remotes() -> TestResult {
    use programs::ir;
    // Carrier of 3 steps at CLKDIV 3 (12 clocks): 38 kHz is 456,000
    // samples/s. A demodulating receiver (low while it sees the carrier)
    // drives GPIO 9.
    let tx = ir::tx(1, 2);
    for (name, words, decoder, fields) in [
        ("ir_nec", ir::nec(0x04, 0x08), "ir_nec:ir=0", "ir_nec=addr:addr-inv:cmd:cmd-inv:warning"),
        ("ir_rc5", ir::rc5(true, 5, 0x35), "ir_rc5:ir=0", "ir_rc5=togglebit-1:address:command"),
        ("ir_sirc", ir::sirc(21, 1, 5), "ir_sirc:ir=0", "ir_sirc=command:address:warning"),
    ] {
        Harness::with_chip(|mut h| {
            h.load(&tx);
            h.configure(0, &tx, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, ..Pins::default() } });
            let mut last_high: Option<u64> = None;
            h.set_external(move |chip, cycle| {
                if chip.output(0) {
                    last_high = Some(cycle);
                }
                chip.drive(1, last_high.is_none_or(|t| cycle - t > 16));
            });
            let line = h.capture(vec![Probe::input(1)]);
            h.ticks(2000);
            h.enable(1);
            h.feed(0, &words, |_| {});
            let periods: u32 = words.iter().map(|w| (w >> 1) + 1).sum();
            h.ticks(12 * periods as usize + 20_000);
            let got = Sigrok::decode(name, &line.borrow(), 456_000, decoder, fields);
            let expected: &[&str] = match name {
                "ir_nec" => &["Address: 0x04", "Address#: 0xFB", "Command: 0x08", "Command#: 0xF7"],
                "ir_rc5" => &["Togglebit: 1", "Address: 5 (Video cassette recorder 1)", "Command: 53 (Play)"],
                _ => &["Command: 0x15", "Address: 0x01"],
            };
            assert_eq!(got, expected, "{name}");
        })?;
    }
    Ok(())
}

#[test]
fn onewire() -> TestResult {
    use programs::onewire;
    // 2 clocks a step instead of 1 us: 2 Msamples/s.
    const US: u64 = 2;
    let mut rom = vec![0x28, 0xFF, 0x4C, 0x8A, 0x10, 0x16, 0x03];
    rom.push(Crc::one_wire(&rom));
    let rom_bits: Vec<bool> = rom.iter().flat_map(|&b| (0..8).map(move |i| b >> i & 1 == 1)).collect();
    let program = onewire::controller();
    Harness::with_chip(|mut h| {
        // A device on GPIO 4: presence pulse after a reset, then READ ROM.
        enum State {
            Idle,
            Command(u8, u8),
            Rom(usize),
        }
        let (mut state, mut fell, mut was_low) = (State::Idle, 0u64, false);
        let (mut hold_until, mut presence) = (0u64, (0u64, 0u64));
        let device = Rc::new(RefCell::new(false));
        let device_low = device.clone();
        h.set_external(move |chip, cycle| {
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
                if width >= 480 * US {
                    presence = (cycle + 30 * US, cycle + 150 * US);
                    state = State::Command(0, 0);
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
            let pulled = cycle < hold_until || (presence.0..presence.1).contains(&cycle);
            *device_low.borrow_mut() = pulled;
            let bus = !(low || pulled);
            chip.uio_in = (chip.uio_in & !(1 << 4)) | u8::from(bus) << 4;
        });
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { set_base: 4, out_base: 4, in_base: 4, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let line = h.capture(vec![Probe::new(|chip: &Chip<'_>| chip.uio_in >> 4 & 1 == 1)]);
        h.enable(1);
        let mut words = vec![onewire::reset(), onewire::byte(0x33)];
        words.extend([onewire::byte(0xFF); 8]);
        let mut replies = Vec::new();
        for w in words {
            h.write(Reg::txf(0), w);
            replies.push(h.receive(0));
        }
        h.ticks(200);
        let got = Sigrok::decode("onewire", &line.borrow(), 2_000_000, "onewire_link:owr=0,onewire_network", "onewire_network");
        let code = rom.iter().rev().fold(0u64, |v, &b| v << 8 | u64::from(b));
        assert_eq!(got, ["Reset/presence: true".to_string(), "ROM command: 0x33 'Read ROM'".into(), format!("ROM: 0x{code:016x}")]);
        let read: Vec<u8> = replies[2..].iter().map(|&w| w as u8).collect();
        assert_eq!(read, rom);
    })
}

#[test]
fn dali() -> TestResult {
    use programs::dali;
    let forward = [dali::forward(dali::short_address(5, true), 254), dali::forward(dali::group_address(3, false), 0x05), dali::forward(dali::broadcast(false), 0x00)];
    let tx = dali::tx(8, 16);
    Harness::with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        for &w in &forward {
            h.write(Reg::txf(0), w);
        }
        h.ticks(3 * 2 * 16 * 19 + 400);
        // Half bits of 16 clocks: 1,200 bit/s at 38,400 samples/s.
        let got = Sigrok::decode("dali", &line.borrow(), 38_400, "dali:dali=0", "dali=address:command:raw");
        assert_eq!(
            got,
            [
                "Startbit: 1", "Raw data: 0A", "Raw data: FE", "Short address: 5", "Arc Power Level: 254",
                "Startbit: 1", "Raw data: 87", "Raw data: 05", "Group address: 3", "Command: 5 (Recall Maximum Level)",
                "Startbit: 1", "Raw data: FF", "Raw data: 00", "BROADCAST", "Command: 0 (Immediate Off)",
            ]
        );
    })
}

#[test]
fn cec() -> TestResult {
    use programs::cec;
    // The CEC line on GPIO 0 (open drain), steps of 4 clocks instead of
    // 50 us; a TV at logical address 0 acknowledges its blocks.
    const STEP: u64 = 4;
    let program = cec::initiator();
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
                        _ = message.len();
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
        let line = h.capture(vec![Probe::new(|chip: &Chip<'_>| chip.uio_in & 1 == 1)]);
        h.enable(1);
        // Image View On from a player (4) to the TV (0), then a poll of
        // address 5, which nobody acknowledges.
        let mut words = cec::message(4, 0, &[0x04]);
        words.extend(cec::message(4, 5, &[]));
        for &w in &words {
            h.write(Reg::txf(0), w);
        }
        h.ticks((STEP as usize) * (2 * 90 + 3 * 52 * 10) + 2000);
        // 50 us steps of 4 clocks: 80,000 samples/s.
        let got = Sigrok::decode("cec", &line.borrow(), 80_000, "cec:cec=0", "cec=st:byte:eom-0:eom-1:ack:nack:warning:frame");
        assert_eq!(got, ["ST", "0x40", "EOM=N", "ACK", "0x04", "EOM=Y", "ACK", "40:04", "ST", "0x45", "EOM=Y", "NACK", "45"]);
    })
}

#[test]
fn sae_j1850_vpw() -> TestResult {
    use programs::j1850;
    // A mode 0x22 request and its answer (this version of the decoder
    // fails on mode 1 frames with data).
    let messages: [&[u8]; 2] = [&[0x6C, 0x10, 0xF1, 0x22, 0x40, 0x00], &[0x6C, 0xF1, 0x10, 0x62, 0x40, 0x00, 0x12]];
    let program = j1850::tx();
    Harness::with_chip(|mut h| {
        h.load(&program);
        // 10 clocks a step instead of 4 us: 2.5 Msamples/s.
        h.configure(0, &program, SmSetup { clkdiv: 9, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        let line = h.capture(vec![Probe::output(0)]);
        h.ticks(1000);
        h.enable(1);
        for m in messages {
            h.feed(0, &j1850::frame(m), |_| {});
        }
        h.ticks(60_000);
        let got = Sigrok::decode("sae_j1850_vpw", &line.borrow(), 2_500_000, "sae_j1850_vpw:data=0", "sae_j1850_vpw=sof:byte:ifs:warn");
        let expected: Vec<String> = messages
            .iter()
            .flat_map(|m| {
                let bytes = m.iter().copied().chain([j1850::crc8(m)]);
                std::iter::once("1x SOF".to_string()).chain(bytes.map(|b| format!("{b:02x}"))).chain(["EOF".to_string()])
            })
            .collect();
        // No warning: every symbol, start of frame and end of data in time.
        assert_eq!(got, expected);
    })
}
