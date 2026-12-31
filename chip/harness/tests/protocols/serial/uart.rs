//! UART frames, and the protocols of devices on them.

use crate::bench::*;
use super::bench::*;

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
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        h.set_external(|chip, _| {
            let level = chip.output(0);
            chip.drive(0, level);
        });
        let line = h.record(|chip| chip.output(0));
        let wire = h.capture(vec![Probe::output(0)]);
        for b in bytes {
            h.write(Reg::txf(0), uart::with_parity(b, 8, Parity::Even));
        }
        h.enable(0b11);
        h.ticks(5 * 12 * 16 + 300);
        let frames = uart_frames(&line.borrow(), 16, 9, 2);
        let expected: Vec<(u32, bool)> = bytes.iter().map(|&b| (uart::with_parity(b, 8, Parity::Even), true)).collect();
        assert_eq!(frames, expected, "on the wire");
        // Even parity: 9 bits with an even number of ones.
        assert!(frames.iter().all(|f| f.0.count_ones() % 2 == 0));
        let got: Vec<Option<u32>> = h.read_words(1, 5)
            .iter()
            .map(|&w| uart::check_parity(w >> 23, 8, Parity::Even))
            .collect();
        assert_eq!(got, bytes.map(Some));
        assert_eq!(uart::check_parity(0x100, 8, Parity::Even), None);
        assert_eq!(uart::check_parity(0x100, 8, Parity::Odd), Some(0));
        assert_eq!(h.read(Reg::IRQ) & 1 << 4, 0, "no framing error");
        // sigrok reads 8E2 on the same line (2 clocks a step, 8 steps a
        // bit), parity and stop bits checked, no warning.
        let s = Sigrok::decode("uart_8e2", &wire.borrow(), 1_843_200, "uart:rx=0:baudrate=115200:parity=even:stop_bits=2", "uart=rx-data:rx-warnings");
        assert_eq!(s, bytes.map(|b| format!("{b:02X}")));
    })
}

#[test]
fn rs485_driver_enable() -> TestResult {
    use programs::rs485;
    // DI GPIO 8, DE GPIO 9; 8 steps per bit at CLKDIV 1.
    let program = rs485::tx(8, 8);
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, side_base: 9, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = lines.clone();
        h.set_monitor(move |chip, _| sink.borrow_mut().push((chip.output(0), chip.output(1))));
        let wire = h.capture(vec![Probe::output(0), Probe::output(1)]);
        h.enable(1);
        // Three bytes back to back, a pause, then one byte.
        for b in [0x41u32, 0x00, 0xFF] {
            h.write(Reg::txf(0), b);
        }
        h.ticks(3 * 160 + 300);
        h.write(Reg::txf(0), 0x5A);
        h.ticks(160 + 200);
        let l = lines.borrow();
        let di: Vec<bool> = l.iter().map(|x| x.0).collect();
        let de: Vec<bool> = l.iter().map(|x| x.1).collect();
        let frames = uart_frames(&di, 16, 8, 1);
        assert_eq!(frames, [(0x41, true), (0x00, true), (0xFF, true), (0x5A, true)]);
        // DI read by sigrok's UART decoder (8 steps of 2 clocks a bit, so a
        // sample rate of 16 x 115,200).
        let got = Sigrok::decode("rs485", &wire.borrow(), 1_843_200, "uart:rx=0:baudrate=115200", "uart=rx-data");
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
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.set_external(|chip, _| {
            let level = chip.output(0);
            chip.drive(0, level);
        });
        let line = h.record(|chip| chip.output(0));
        let wire = h.capture(vec![Probe::output(0)]);
        h.enable(0b11);
        let words: Vec<u32> = frame.iter().map(|&b| sbus::word(b)).collect();
        let mut got = Vec::new();
        h.feed(0, &words, |h| {
            h.drain(1, &mut got);
        });
        for _ in 0..12 {
            h.ticks(240);
            h.drain(1, &mut got);
        }
        let bytes: Vec<u8> = got.iter().map(|&w| sbus::byte(w).expect("parity")).collect();
        assert_eq!(bytes, frame);
        let (ch, flags) = sbus::decode(&frame.try_into().unwrap()).expect("header and footer");
        assert_eq!(ch, channels);
        assert_eq!(flags, 0b1001);
        assert_eq!(h.read(Reg::IRQ) >> 4 & 1, 0, "no framing error");
        // The receiver and sigrok's S.BUS decoder read the same line alike.
        let s = Sigrok::decode("sbus_rx", &wire.borrow(), 2_000_000, "uart:rx=0:baudrate=100000:parity=even:stop_bits=2:invert_rx=yes,sbus_futaba", "sbus_futaba");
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
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        h.set_external(|chip, _| {
            let level = chip.output(0);
            chip.drive(0, level);
        });
        let wire = h.record(|chip| chip.output(0));
        h.enable(0b11);
        let mut got = Vec::new();
        h.feed(0, &messages, |h| {
            h.drain(1, &mut got);
        });
        for _ in 0..6 {
            h.ticks(200);
            h.drain(1, &mut got);
        }
        assert_eq!(uart_frames(&wire.borrow(), 16, 8, 1).len(), messages.len());
        assert_eq!(h.read(Reg::IRQ) >> 4 & 1, 0, "no framing error");
        let got: Vec<u8> = got.iter().map(|w| (w >> 24) as u8).collect();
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
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 0, pins });
        // 420,000 baud from 60 MHz: 17 + 219/256 clocks a step.
        let clkdiv = ferisc::ClockDivider::from_rates(60_000_000, crsf::STEP_HZ).unwrap().to_clkdiv();
        assert_eq!(clkdiv, 0x00DB_0010);
        for sm in 0..2 {
            h.set_clkdiv(sm, 16, 0xDB);
        }
        h.exec(0, instr!(set(pins, 1)));
        h.loop_back();
        let line = h.record(|chip| chip.output(0));
        let wire = h.capture(vec![Probe::output(0)]);
        h.enable(0b11);
        let mut got = Vec::new();
        let words: Vec<u32> = frame.iter().map(|&b| u32::from(b)).collect();
        h.feed(0, &words, |h| h.drain(1, &mut got));
        for _ in 0..40 {
            h.ticks(400);
            h.drain(1, &mut got);
        }
        let bytes: Vec<u8> = got.iter().map(|&w| (w >> 24) as u8).collect();
        assert_eq!(bytes, frame);
        let (kind, payload) = crsf::parse(&bytes).expect("a good frame");
        assert_eq!(kind, crsf::RC_CHANNELS_PACKED);
        assert_eq!(crsf::channels(payload), Some(channels));
        assert_eq!(h.read(Reg::IRQ) >> 4 & 1, 0, "no framing error");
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
        let s = Sigrok::decode("crsf", &wire.borrow(), 60_000_000, "uart:rx=0:baudrate=420000", "uart=rx-data:rx-warnings");
        assert_eq!(s, frame.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>());
    })
}

#[test]
fn nmea_0183_sentences() -> TestResult {
    use programs::nmea;
    // The usual reference sentence and its checksum.
    let gga = "GPGGA,123519,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,";
    assert_eq!(nmea::sentence(gga), format!("${gga}*47\r\n"));
    Harness::with_chip(|mut h| {
        let text = [nmea::sentence(gga), nmea::sentence("GPRMC,225446,A,4916.45,N,12311.12,W,000.5,054.7,191194,020.3,E")].concat();
        let got = uart_bytes(&mut h, text.as_bytes(), 4800);
        let got = String::from_utf8(got).expect("ASCII");
        let lines: Vec<&str> = got.split_inclusive('\n').collect();
        assert_eq!(lines.len(), 2);
        let fields = nmea::parse(lines[0]).expect("good checksum");
        assert_eq!((fields[0], fields[2], fields[9]), ("GPGGA", "4807.038", "545.4"));
        assert_eq!(nmea::parse(lines[1]).expect("good checksum")[0], "GPRMC");
        assert_eq!(nmea::parse(&lines[0].replace("4807", "4808")), None, "checksum catches a change");
    })
}

#[test]
fn swo_itm_trace() -> TestResult {
    use programs::itm;
    // A Cortex-M's SWO in UART mode at 2 Mbaud: a synchronisation packet,
    // printf on port 0, a 32-bit event on port 5.
    let mut stream = itm::SYNC.to_vec();
    for &c in b"hi\n" {
        stream.extend(itm::stimulus(0, u32::from(c), 1));
    }
    stream.extend(itm::stimulus(5, 0xDEAD_BEEF, 4));
    stream.extend(itm::stimulus(31, 0x1234, 2));
    Harness::with_chip(|mut h| {
        let frames: Vec<u32> = stream.iter().map(|&b| u32::from(b)).collect();
        let (got, error, line) = uart_wire(&mut h, &frames, 8, 1, 16_000_000);
        assert!(!error);
        let got: Vec<u8> = got.into_iter().map(|w| w as u8).collect();
        assert_eq!(got, stream);
        // sigrok's ITM decoder on its UART decoder (it prints the text of
        // port 0 only after 16 idle byte times, so not here).
        let trace = Sigrok::decode("swo_itm", &line, 60_000_000, "uart:rx=0:baudrate=2000000,arm_itm", "arm_itm=software");
        assert_eq!(trace, ["5: 0xdeadbeef", "31: 0x1234"]);
        assert_eq!(itm::decode(&got), [(0, 0x68, 1), (0, 0x69, 1), (0, 0x0A, 1), (5, 0xDEAD_BEEF, 4), (31, 0x1234, 2)]);
    })
}

#[test]
fn dynamixel_protocol_2_packets() -> TestResult {
    use programs::dynamixel;
    // The manual's example: ping to ID 1 is FF FF FD 00 01 03 00 01 19 4E.
    assert_eq!(dynamixel::packet(1, dynamixel::PING, &[]), [0xFF, 0xFF, 0xFD, 0x00, 0x01, 0x03, 0x00, 0x01, 0x19, 0x4E]);
    // Write goal position (address 116) with parameters that need stuffing.
    let params = [116, 0, 0xFF, 0xFF, 0xFD, 0x00];
    let write = dynamixel::packet(1, dynamixel::WRITE, &params);
    assert_eq!(write.len(), 10 + params.len() + 1, "one stuffing byte");
    Harness::with_chip(|mut h| {
        let got = uart_bytes(&mut h, &write, 1_000_000);
        assert_eq!(dynamixel::parse(&got), Some((1, dynamixel::WRITE, params.to_vec())));
        let status = dynamixel::packet(1, dynamixel::STATUS, &[0x00, 0x06, 0x04, 0x26]);
        let got = uart_bytes(&mut h, &status, 1_000_000);
        assert_eq!(dynamixel::parse(&got), Some((1, dynamixel::STATUS, vec![0x00, 0x06, 0x04, 0x26])));
    })
}

#[test]
fn flysky_ibus_frames() -> TestResult {
    use programs::ibus;
    let mut channels = [1500u16; 14];
    channels[0] = 1000;
    channels[3] = 2000;
    let frame = ibus::frame(&channels);
    assert_eq!(frame.len(), 32);
    Harness::with_chip(|mut h| {
        let got = uart_bytes(&mut h, &frame, 115_200);
        assert_eq!(ibus::channels(&got), Some(channels));
        let mut bad = got.clone();
        bad[5] ^= 0x80;
        assert_eq!(ibus::channels(&bad), None);
    })
}
