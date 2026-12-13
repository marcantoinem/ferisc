//! Serial links (UART family) and fieldbuses: the programs of this family in
//! [docs/programs.md](../../docs/programs.md), on the whole chip.

use crate::common::*;
use std::collections::VecDeque;

/// Decodes DMX512 packets from the line, one sample per clock, `bit`
/// clocks per bit: the break and mark-after-break lengths, then the slots.
fn dmx_decode(samples: &[bool], bit: usize) -> Vec<(usize, usize, Vec<u8>)> {
    let mut packets = Vec::new();
    let mut i = 0;
    while let Some(start) = samples[i..].iter().position(|&s| !s) {
        let brk = start + i;
        let brk_len = samples[brk..]
            .iter()
            .position(|&s| s)
            .unwrap_or(samples.len() - brk);
        if brk + brk_len >= samples.len() {
            break;
        }
        let mab = brk + brk_len;
        let mab_len = samples[mab..]
            .iter()
            .position(|&s| !s)
            .unwrap_or(samples.len() - mab);
        let mut slots = Vec::new();
        let mut j = mab + mab_len;
        loop {
            // A start bit: 11 bits, 2 stop bits high.
            let sample = |k: usize| samples[j + k * bit + bit / 2];
            assert!(!sample(0), "start bit");
            slots.push((1..=8).fold(0u8, |b, k| b | u8::from(sample(k)) << (k - 1)));
            assert!(sample(9) && sample(10), "two stop bits");
            j += 11 * bit;
            // The next slot starts within two bits, unless the packet is
            // over: then the line idles, or the next break comes (longer
            // than any slot's low levels).
            match samples[j..].iter().position(|&s| !s) {
                Some(gap) if gap < 2 * bit => {
                    let low = samples[j + gap..]
                        .iter()
                        .position(|&s| s)
                        .unwrap_or(samples.len());
                    if low > 10 * bit {
                        break;
                    }
                    j += gap;
                }
                _ => break,
            }
        }
        packets.push((brk_len, mab_len, slots));
        i = j;
    }
    packets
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
fn dmx512_packets() -> TestResult {
    use ferisc::programs::dmx512;
    const US: usize = 60;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = dmx512::tx();
    h.load(&program);
    h.configure(
        0,
        &program,
        SmSetup {
            clkdiv: 59,
            pins: Pins {
                out_base: 8,
                set_base: 8,
                ..Pins::default()
            },
        },
    );
    h.exec(0, instr!(set(pins, 1)));
    h.ticks(2 * US); // the instruction runs on the next step, 1 us apart
    let line = record(&mut h, |chip| chip.uo_out & 1 == 1);
    h.enable(1);
    let packets: [&[u8]; 2] = [
        &[0x00, 0xFF, 0x80, 0x00, 0x01, 0x7F, 0x55, 0xAA, 0x10],
        &[0xCC, 0x01, 0x02],
    ];
    for slots in packets {
        queue(&mut h, 0, slots.len() as u32 - 1);
        for &slot in slots {
            queue(&mut h, 0, u32::from(slot));
        }
    }
    h.ticks(1000 * US);
    let decoded = dmx_decode(&line.borrow(), 4 * US);
    assert_eq!(decoded.len(), 2);
    for ((brk, mab, slots), expected) in decoded.into_iter().zip(packets) {
        assert!(brk >= 92 * US, "break of {} us", brk / US);
        assert!(
            (12 * US..=20 * US).contains(&mab),
            "mark after break of {} us",
            mab / US
        );
        assert_eq!(slots, expected);
    }
    Ok(())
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
        let wire = capture(&mut h, vec![output(0)]);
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
        // sigrok reads 8E2 on the same line (2 clocks a step, 8 steps a
        // bit), parity and stop bits checked, no warning.
        let s = sigrok("uart_8e2", &wire.borrow(), 1_843_200, "uart:rx=0:baudrate=115200:parity=even:stop_bits=2", "uart=rx-data:rx-warnings");
        assert_eq!(s, bytes.map(|b| format!("{b:02X}")));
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
        let wire = capture(&mut h, vec![output(0), output(1)]);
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
        // DI read by sigrok's UART decoder (8 steps of 2 clocks a bit, so a
        // sample rate of 16 x 115,200).
        let got = sigrok("rs485", &wire.borrow(), 1_843_200, "uart:rx=0:baudrate=115200", "uart=rx-data");
        assert_eq!(got, ["41", "00", "FF", "5A"]);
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
        let wire = capture(&mut h, vec![output(0)]);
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
        // The receiver and sigrok's S.BUS decoder read the same line alike.
        let s = sigrok("sbus_rx", &wire.borrow(), 2_000_000, "uart:rx=0:baudrate=100000:parity=even:stop_bits=2:invert_rx=yes,sbus_futaba", "sbus_futaba");
        let mut seen = vec!["0x0f".to_string()];
        seen.extend(channels.iter().map(|c| c.to_string()));
        seen.extend(["1", "0", "0", "1", "0x00"].map(String::from));
        assert_eq!(s, seen);
        // On the wire: inverted 8E2, a start bit high for 10 steps.
        let first = runs(&line.borrow()).iter().find(|r| r.0).map(|r| r.1);
        assert_eq!(first, Some(20), "start bit of byte 0x0F: high, then data bit 0 low");
        assert_eq!(sbus::byte((0x0F | 1 << 8) << 23), None, "a parity error");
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
        let wire = capture(&mut h, vec![output(0)]);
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
        // The receiver and sigrok's DMX512 decoder read the same line alike.
        let decoders = "uart:rx=0:baudrate=250000:stop_bits=2,dmx512:format=hex:show_zero=yes";
        let s = sigrok("dmx512_rx", &wire.borrow(), 2_000_000, decoders, "dmx512=startcode:chan_data:break:error");
        // (It shows the slots of start code 0 only.)
        let mut seen = vec!["BREAK".to_string(), "STARTCODE 00".to_string()];
        seen.extend(packets[0][1..].iter().enumerate().map(|(i, s)| format!("CHANNEL {}: {s:02X}", i + 1)));
        seen.extend(["BREAK".to_string(), "STARTCODE 17".to_string()]);
        assert_eq!(s, seen);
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
        let wire = capture(&mut h, vec![line(0)]);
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
        // The line as sigrok reads SDI-12 (1200 baud 7E1, inverted): the
        // break, then the command and the answer, parity checked.
        let got = sigrok("sdi12", &wire.borrow(), 19_200, "uart:rx=0:baudrate=1200:data_bits=7:parity=even:invert_rx=yes", "uart=rx-data:rx-break:rx-warnings");
        let mut expected: Vec<String> = ["00", "Frame error", "Break condition"].map(String::from).to_vec();
        expected.extend(b"0M!00011\r\n".iter().map(|b| format!("{b:02X}")));
        assert_eq!(got, expected);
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
        let wire = capture(&mut h, vec![output(0)]);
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
        // At the real rate: sigrok reads the frame at exactly 420,000 baud
        // from samples at 60 MHz (the fractional divider), with no warning.
        let s = sigrok("crsf", &wire.borrow(), 60_000_000, "uart:rx=0:baudrate=420000", "uart=rx-data:rx-warnings");
        assert_eq!(s, frame.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>());
    })
}

/// A T=0 smart card on the I/O line (GPIO 0, open drain with the card's
/// pull-up), timed by the CLK it gets from the chip: an etu is 372 of its
/// clock cycles. It answers each character it receives with the next
/// entry of `script` (bytes to send once that many characters came in),
/// signals a parity error on the received characters listed in `reject`,
/// and sends the characters listed in `bad_parity` once with a wrong
/// parity bit.
struct Card {
    t: u64,
    clk: bool,
    line: bool,
    low_from: u64,
    low_until: u64,
    rx: Option<(u64, Vec<bool>)>,
    rx_blocked_until: u64,
    received: Vec<Result<u8, u8>>,
    reject: Vec<usize>,
    script: VecDeque<(usize, Vec<u8>)>,
    queue: VecDeque<u8>,
    tx: Option<(u64, [bool; 10])>,
    tx_ready_at: u64,
    sent: usize,
    bad_parity: Vec<usize>,
    repeats: usize,
    /// The reader drove the line high while the card pulled it low.
    clashes: usize,
}

const ETU: u64 = 372;

impl Card {
    fn new(script: Vec<(usize, Vec<u8>)>, reject: Vec<usize>, bad_parity: Vec<usize>) -> Card {
        Card {
            t: 0,
            clk: false,
            line: true,
            low_from: 0,
            low_until: 0,
            rx: None,
            rx_blocked_until: 0,
            received: Vec::new(),
            reject,
            script: script.into(),
            queue: VecDeque::new(),
            tx: None,
            tx_ready_at: 0,
            sent: 0,
            bad_parity,
            repeats: 0,
            clashes: 0,
        }
    }

    /// The level the card drives (false = low), at card clock `t`.
    fn card_low(&self) -> bool {
        let signal = self.t >= self.low_from && self.t < self.low_until;
        let bit = self.tx.is_some_and(|(start, bits)| {
            let k = (self.t - start) / ETU;
            k < 10 && !bits[k as usize]
        });
        signal || bit
    }

    /// One system clock: `reader` is the reader's drive (None when it lets
    /// go), `clk` the CLK pin. Returns the line.
    fn clock(&mut self, reader: Option<bool>, clk: bool) -> bool {
        let rising = clk && !self.clk;
        self.clk = clk;
        if rising {
            self.t += 1;
            self.card_clock();
        }
        let card_low = self.card_low();
        if card_low && reader == Some(true) {
            self.clashes += 1;
        }
        !(card_low || reader == Some(false))
    }

    fn card_clock(&mut self) {
        let t = self.t;
        // Reception: a falling edge starts a character, sampled mid-etu.
        if self.tx.is_none() && self.rx.is_none() && t >= self.rx_blocked_until && !self.line {
            self.rx = Some((t, Vec::new()));
        }
        if let Some((start, bits)) = self.rx.as_mut() {
            let start = *start;
            if t >= start + ETU / 2 + ETU * bits.len() as u64 {
                bits.push(self.line);
            }
            if bits.len() == 10 {
                let byte = (1..9).fold(0u8, |b, i| b | u8::from(bits[i]) << (i - 1));
                let even = bits[1..10].iter().filter(|&&b| b).count() % 2 == 0;
                let index = self.received.len();
                if !even || self.reject.contains(&index) {
                    // Error signal from 10.5 etu, for an etu.
                    self.low_from = start + 21 * ETU / 2;
                    self.low_until = self.low_from + ETU;
                    self.reject.retain(|&r| r != index);
                    self.received.push(Err(byte));
                } else {
                    self.received.push(Ok(byte));
                    let good = self.received.iter().filter(|r| r.is_ok()).count();
                    if self.script.front().is_some_and(|(n, _)| *n == good) {
                        let (_, bytes) = self.script.pop_front().unwrap();
                        self.queue.extend(bytes);
                    }
                }
                self.rx = None;
                self.rx_blocked_until = start + 12 * ETU;
                // 16 etu between start bits in opposite directions.
                self.tx_ready_at = self.tx_ready_at.max(start + 16 * ETU);
            }
        }
        // Transmission.
        if self.tx.is_none() && self.rx.is_none() && t >= self.tx_ready_at && self.line {
            if let Some(&byte) = self.queue.front() {
                let mut bits = [false; 10];
                for i in 0..8 {
                    bits[1 + i] = byte >> i & 1 == 1;
                }
                bits[9] = byte.count_ones() % 2 == 1;
                if self.bad_parity.contains(&self.sent) {
                    bits[9] = !bits[9];
                }
                self.tx = Some((t, bits));
            }
        }
        if let Some((start, _)) = self.tx
            && t == start + 11 * ETU
        {
            if self.line {
                self.queue.pop_front();
                self.tx_ready_at = start + 12 * ETU;
            } else {
                // The reader's error signal: again, 2 etu after it.
                self.bad_parity.retain(|&b| b != self.sent);
                self.repeats += 1;
                self.tx_ready_at = start + 14 * ETU;
            }
            self.sent += 1;
            self.tx = None;
            self.rx_blocked_until = self.tx_ready_at.min(start + 13 * ETU);
        }
    }
}

#[test]
fn iso7816_t0_command_with_error_signalling() -> TestResult {
    use programs::{clock, iso7816};
    // CLK at 30 MHz (clock::square(1, 1) at CLKDIV 0), so an etu is 744
    // clocks: 24 steps of 31 clocks (CLKDIV 30).
    let (reader, clk) = (iso7816::reader(24), clock::square(1, 1));
    // SELECT (00 A4 04 00 02), the card's procedure byte (A4: send the
    // data), the data (3F 00), the status 90 00. The card sends the
    // procedure byte with a bad parity once and rejects the first data
    // byte once.
    let card = Rc::new(RefCell::new(Card::new(vec![(5, vec![0xA4]), (7, vec![0x90, 0x00])], vec![5], vec![0])));
    let model = card.clone();
    with_chip(|mut h| {
        h.load_into(0b01, &reader);
        h.load_into(0b10, &clk);
        h.configure(0, &reader, SmSetup { clkdiv: 30, pins: Pins { out_base: 0, set_base: 0, in_base: 0, jmp_pin: 0, ..Pins::default() } });
        h.configure(1, &clk, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        h.external = Some(Box::new(move |chip, _| {
            let reader = (chip.uio_oe & 1 == 1).then_some(chip.uio_out & 1 == 1);
            let mut card = model.borrow_mut();
            let line = card.clock(reader, chip.uo_out & 1 == 1);
            card.line = line;
            chip.uio_in = (chip.uio_in & !1) | u8::from(line);
        }));
        h.enable(0b11);
        let etu = 744;
        for b in [0x00, 0xA4, 0x04, 0x00, 0x02] {
            queue(&mut h, 0, iso7816::send(b));
        }
        // The procedure byte: first with its parity error, then again.
        h.write(reg::txf(0), iso7816::RECEIVE);
        h.write(reg::txf(0), iso7816::RECEIVE);
        assert_eq!(iso7816::received(receive(&mut h, 0)), Err(iso7816::ParityError(0xA4)));
        assert_eq!(iso7816::received(receive(&mut h, 0)), Ok(0xA4));
        // 16 etu after the card's character, the data, then the status.
        h.ticks(6 * etu);
        for b in [0x3F, 0x00] {
            queue(&mut h, 0, iso7816::send(b));
        }
        queue(&mut h, 0, iso7816::RECEIVE);
        queue(&mut h, 0, iso7816::RECEIVE);
        let (sw1, sw2) = (receive(&mut h, 0), receive(&mut h, 0));
        assert_eq!((iso7816::received(sw1), iso7816::received(sw2)), (Ok(0x90), Ok(0x00)), "{sw1:08x} {sw2:08x}");
        let card = card.borrow();
        assert_eq!(
            card.received,
            [Ok(0x00), Ok(0xA4), Ok(0x04), Ok(0x00), Ok(0x02), Err(0x3F), Ok(0x3F), Ok(0x00)],
            "the card got the header and the data, the first 3F twice"
        );
        assert_eq!(card.repeats, 1, "the card sent its procedure byte twice");
        assert_eq!(card.clashes, 0);
    })
}

#[test]
fn arinc_429_words() -> TestResult {
    use programs::{arinc429, parallel};
    // HI-A on GPIO 8, HI-B on GPIO 9 (to a line driver): half bits of 30
    // steps at CLKDIV 9, 100 kbit/s. The line receiver's outputs (GPIO 8
    // and 9 inputs) are sampled 4 times a bit by parallel::capture.
    let (tx, capture) = (arinc429::tx(30), parallel::capture(2, 15, None));
    let words = [arinc429::word(0o203, 0, 0x2_3456, 3), arinc429::word(0o310, 2, 0x7_FFFF, 0), arinc429::word(0o001, 1, 0, 1)];
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &capture);
        h.configure(0, &tx, SmSetup { clkdiv: 9, pins: Pins { set_base: 8, ..Pins::default() } });
        h.configure(1, &capture, SmSetup { clkdiv: 9, pins: Pins { in_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        let lines = record(&mut h, |chip| chip.uo_out & 3 != 0);
        h.external = Some(Box::new(|chip, _| {
            let (a, b) = (out_pin(chip, 0), out_pin(chip, 1));
            assert!(!(a && b), "HI-A and HI-B at once");
            drive(chip, 0, a);
            drive(chip, 1, b);
        }));
        for &w in &words {
            h.write(reg::txf(0), w);
        }
        h.enable(0b11);
        let mut samples = Vec::new();
        for _ in 0..(3 * 36 * 600 + 2000) / 1000 {
            h.ticks(1000);
            while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                let w = h.read(reg::rxf(1));
                samples.extend((0..16).map(|i| (w >> (2 * i) & 1 == 1, w >> (2 * i + 1) & 1 == 1)));
            }
        }
        let got = arinc429::decode(&samples, 4);
        assert_eq!(got, words);
        assert_eq!(arinc429::fields(got[0]), Some((0o203, 0, 0x2_3456, 3)));
        assert_eq!(arinc429::fields(got[1] ^ 1 << 12), None, "parity error");
        // Bits of 300 clocks high then 300 null, 4 null bits between words.
        let r = runs(&lines.borrow());
        let highs: Vec<usize> = r.iter().filter(|x| x.0).map(|x| x.1).collect();
        assert_eq!(highs.len(), 96);
        assert!(highs.iter().all(|&n| n == 300), "{highs:?}");
        let gaps: Vec<usize> = r[1..r.len() - 1].iter().filter(|x| !x.0).map(|x| x.1).collect();
        assert!(gaps.iter().all(|&n| n == 300 || n == 300 + 4 * 600), "{gaps:?}");
        assert_eq!(gaps.iter().filter(|&&n| n > 300).count(), 2);
    })
}
