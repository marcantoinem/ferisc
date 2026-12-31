//! Fieldbuses and vehicle links.

use crate::bench::*;
use super::bench::*;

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
fn lin_frames() -> TestResult {
    use programs::{lin, uart};
    // Commander on SM0, a responder's receiver (uart::rx) on SM1, looped
    // back: header of frame 0x10, then a 3-byte response.
    let tx = lin::tx(8);
    let rx = uart::rx(8, 4);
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
        let data = [0x01u8, 0x80, 0xFF];
        let words: Vec<u32> = lin::header(0x10).into_iter().chain(lin::response(0x10, &data)).collect();
        h.enable(0b11);
        h.feed(0, &words, |_| {});
        h.ticks(8 * 16 * 10 + 400);
        // The break: 13 bits low, then the delimiter.
        let r = runs(&line.borrow());
        let low = r.iter().find(|x| !x.0).expect("a break");
        assert_eq!(low.1, 13 * 16, "break of 13 bits");
        assert_eq!(h.read(Reg::IRQ) >> 4 & 1, 1, "the break is a framing error");
        let got: Vec<u8> = h.read_words(1, 6).iter().map(|w| (w >> 24) as u8).collect();
        let check = lin::checksum(lin::pid(0x10), &data, true);
        assert_eq!(got, [0x55, 0x50, 0x01, 0x80, 0xFF, check]);
        // The parity bits and checksums of the specification's examples.
        assert_eq!([0x00, 0x01, 0x3C, 0x3D, 0x10].map(lin::pid), [0x80, 0xC1, 0x3C, 0x7D, 0x50]);
        assert_eq!(lin::checksum(0x4A, &[0x55, 0x93, 0xE5], true), 0xE6);
        assert_eq!(lin::checksum(0x4A, &[0x55, 0x93, 0xE5], false), 0x31);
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
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, side_base: 9, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        h.loop_back();
        h.enable(0b11);
        let mut got = Vec::new();
        for f in [&request, &response] {
            h.feed(0, &modbus::words(f), |h| h.drain(1, &mut got));
            for _ in 0..8 {
                h.ticks(200);
                h.drain(1, &mut got);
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
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, jmp_pin: 0, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.set_external(sdi12_sensor(16, "00011\r\n", commands.clone()));
        let wire = h.capture(vec![Probe::line(0)]);
        h.enable(0b11);
        h.write(Reg::txf(0), sdi12::BREAK);
        h.ticks(20 * 16);
        let mut got = Vec::new();
        h.feed(0, &sdi12::command("0M!"), |h| h.drain(1, &mut got));
        for _ in 0..12 {
            h.ticks(160);
            h.drain(1, &mut got);
        }
        assert_eq!(*commands.borrow(), ["0M!"]);
        let text: String = got.iter().map(|&w| sdi12::decode(w).expect("parity") as char).collect();
        // The receiver reads the command go by, then the answer.
        assert_eq!(text, "0M!00011\r\n");
        assert_eq!(h.read(Reg::IRQ) >> 4 & 1, 1, "the break is a framing error");
        // The line as sigrok reads SDI-12 (1200 baud 7E1, inverted): the
        // break, then the command and the answer, parity checked.
        let got = Sigrok::decode("sdi12", &wire.borrow(), 19_200, "uart:rx=0:baudrate=1200:data_bits=7:parity=even:invert_rx=yes", "uart=rx-data:rx-break:rx-warnings");
        let mut expected: Vec<String> = ["00", "Frame error", "Break condition"].map(String::from).to_vec();
        expected.extend(b"0M!00011\r\n".iter().map(|b| format!("{b:02X}")));
        assert_eq!(got, expected);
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
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &capture);
        h.configure(0, &tx, SmSetup { clkdiv: 9, pins: Pins { set_base: 8, ..Pins::default() } });
        h.configure(1, &capture, SmSetup { clkdiv: 9, pins: Pins { in_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        let lines = h.record(|chip| chip.uo_out & 3 != 0);
        h.set_external(|chip, _| {
            let (a, b) = (chip.output(0), chip.output(1));
            assert!(!(a && b), "HI-A and HI-B at once");
            chip.drive(0, a);
            chip.drive(1, b);
        });
        for &w in &words {
            h.write(Reg::txf(0), w);
        }
        h.enable(0b11);
        let mut captured = Vec::new();
        for _ in 0..(3 * 36 * 600 + 2000) / 1000 {
            h.ticks(1000);
            h.drain(1, &mut captured);
        }
        let pairs = |w: u32| (0..16).map(move |i| (w >> (2 * i) & 1 == 1, w >> (2 * i + 1) & 1 == 1));
        let samples: Vec<_> = captured.iter().copied().flat_map(pairs).collect();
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

/// Bytes through an 8E1 link at `baud`, the parity checked.
fn uart_bytes_8e1(h: &mut Harness<'_>, bytes: &[u8], baud: u64) -> Vec<u8> {
    use programs::uart::{Parity, check_parity, with_parity};
    let frames: Vec<u32> = bytes.iter().map(|&b| with_parity(u32::from(b), 8, Parity::Even)).collect();
    let (got, error) = uart_link(h, &frames, 9, 1, baud * 8);
    assert!(!error, "framing error");
    got.into_iter().map(|w| check_parity(w, 8, Parity::Even).expect("even parity") as u8).collect()
}

#[test]
fn j1708_messages() -> TestResult {
    use programs::j1708;
    // Engine (MID 128): road speed (PID 84) 55 mph in 0.5 mph units.
    let message = j1708::message(128, &[84, 110]);
    assert_eq!(message.iter().fold(0u8, |s, &b| s.wrapping_add(b)), 0);
    Harness::with_chip(|mut h| {
        let got = uart_bytes(&mut h, &message, 9600);
        assert_eq!(j1708::parse(&got), Some((128, &[84u8, 110][..])));
        let mut bad = got.clone();
        bad[1] ^= 1;
        assert_eq!(j1708::parse(&bad), None);
    })
}

#[test]
fn io_link_m_sequences() -> TestResult {
    use programs::{iolink, uart};
    // COM2 (38,400 baud) 8E1. The master reads direct parameter page
    // address 2 (MinCycleTime), the device answers.
    let request = iolink::master(true, iolink::PAGE, 2, None);
    let answer = iolink::device(Some(0x1E), false, true);
    assert!(iolink::check(&request) && iolink::check(&answer));
    Harness::with_chip(|mut h| {
        let (got, error) = uart_link(&mut h, &iolink::frames(&request), 9, 1, 38_400 * 8);
        assert!(!error);
        let got: Vec<u8> = got.iter().map(|&f| uart::check_parity(f, 8, uart::Parity::Even).expect("parity") as u8).collect();
        assert_eq!(got, request, "the device's view");
        assert!(iolink::check(&got));
        let (back, _) = uart_link(&mut h, &iolink::frames(&answer), 9, 1, 38_400 * 8);
        let back: Vec<u8> = back.iter().map(|&f| f as u8).collect();
        assert_eq!(back, answer, "the master's view");
        assert_eq!(back[1] & 0x40, 0x40, "process data valid");
        let mut bad = back.clone();
        bad[0] ^= 0x10;
        assert!(!iolink::check(&bad));
    })
}

#[test]
fn k_line_fast_init_and_messages() -> TestResult {
    use programs::{kline, uart};
    // 10,400 baud 8N1 on GPIO 8, looped back like the transceiver's echo.
    let (tx, rx) = (uart::tx(8), uart::rx(8, 4));
    let start = kline::message(true, kline::ECU, kline::TESTER, &[kline::START_COMMUNICATION]);
    assert_eq!(start, [0xC1, 0x33, 0xF1, 0x81, 0x66], "StartCommunication as in ISO 14230-2");
    let reply = kline::message(false, kline::TESTER, 0x10, &[kline::START_COMMUNICATION_OK, 0xEF, 0x8F]);
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure_at(0, &tx, 10_400 * 8, pins);
        h.configure_at(1, &rx, 10_400 * 8, pins);
        h.exec(0, instr!(set(pins, 1)));
        let line = h.record(|chip| chip.output(0));
        let wire = h.capture(vec![Probe::output(0)]);
        h.loop_back();
        // Fast init: 25 ms low, 25 ms high (1.5 million clocks each); the
        // receiver starts after it.
        h.exec(0, instr!(set(pins, 0)));
        h.ticks(1_500_000);
        h.exec(0, instr!(set(pins, 1)));
        h.ticks(1_500_000);
        h.enable(0b11);
        let mut got = Vec::new();
        let words: Vec<u32> = [start.clone(), reply.clone()].concat().iter().map(|&b| u32::from(b)).collect();
        h.feed(0, &words, |h| h.drain(1, &mut got));
        for _ in 0..120 {
            h.ticks(5000);
            h.drain(1, &mut got);
        }
        let bytes: Vec<u8> = got.iter().map(|&w| (w >> 24) as u8).collect();
        assert_eq!(kline::parse(&bytes), Some((kline::ECU, kline::TESTER, &[kline::START_COMMUNICATION][..])));
        assert_eq!(kline::parse(&bytes[start.len()..]), Some((kline::TESTER, 0x10, &[0xC1u8, 0xEF, 0x8F][..])));
        // The wake-up pattern on the line.
        let r = runs(&line.borrow());
        assert!(r.iter().any(|&(level, n)| !level && (1_500_000..1_502_000).contains(&n)), "fast init low: 25 ms");
        // sigrok's uart reads the bytes after the wake-up pattern.
        let got = Sigrok::decode("k_line", &wire.borrow(), 60_000_000, "uart:rx=0:baudrate=10400", "uart=rx-data");
        let expected: Vec<String> = [start, reply].concat().iter().map(|b| format!("{b:02X}")).collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn profibus_dp_telegrams() -> TestResult {
    use programs::profibus;
    // A master (address 2) sends output data to slave 5 at 19.2 kbit/s 8E1.
    let telegram = profibus::sd2(5, 2, 0x5D, &[0x11, 0x22]);
    Harness::with_chip(|mut h| {
        let got = uart_bytes_8e1(&mut h, &telegram, 19_200);
        assert_eq!(profibus::parse_sd2(&got), Some((5, 2, 0x5D, &[0x11u8, 0x22][..])));
        let mut bad = got.clone();
        bad[7] ^= 4;
        assert_eq!(profibus::parse_sd2(&bad), None, "FCS");
    })
}

#[test]
fn m_bus_meter_reading() -> TestResult {
    use programs::mbus::{self, Frame};
    // The master asks meter 1 for its data (REQ_UD2), the meter answers.
    let request = mbus::short(mbus::REQ_UD2, 1);
    assert_eq!(request, [0x10, 0x5B, 0x01, 0x5C, 0x16]);
    let answer = mbus::long(mbus::RSP_UD, 1, 0x72, &[0x78, 0x56, 0x34, 0x12, 0x0C, 0x13, 0x27, 0x04, 0x85, 0x02]);
    Harness::with_chip(|mut h| {
        let got = uart_bytes_8e1(&mut h, &request, 2400);
        assert_eq!(mbus::parse(&got), Some(Frame::Short { c: mbus::REQ_UD2, address: 1 }));
        let got = uart_bytes_8e1(&mut h, &answer, 2400);
        match mbus::parse(&got) {
            Some(Frame::Long { c, address, ci, data }) => {
                assert_eq!((c, address, ci), (mbus::RSP_UD, 1, 0x72));
                assert_eq!(data[..4], [0x78, 0x56, 0x34, 0x12], "identification number 12345678");
            }
            other => panic!("{other:?}"),
        }
    })
}
