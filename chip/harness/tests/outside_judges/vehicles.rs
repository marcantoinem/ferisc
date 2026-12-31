//! Model railways, remote control and car sensors.

use crate::bench::*;

#[test]
fn dshot600() -> TestResult {
    use programs::dshot;
    let program = dshot::tx();
    // The last frame has a wrong checksum: the decoder must see it.
    let frames = [
        dshot::frame(48, false),
        dshot::frame(1046, true),
        dshot::frame(2047, false),
        dshot::frame(0, false),
        dshot::frame(1000, false) ^ 1 << 16,
    ];
    Harness::with_chip(|mut h| {
        h.load(&program);
        // One step a clock: 4.8 M samples/s is DShot600's step rate.
        h.configure(
            0,
            &program,
            SmSetup {
                clkdiv: 0,
                pins: Pins {
                    side_base: 8,
                    ..Pins::default()
                },
            },
        );
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        for f in frames {
            h.write(Reg::txf(0), f);
            h.ticks(16 * 8 + 60);
        }
        let got = judge(
            "dshot600",
            &line.borrow(),
            dshot::step_hz(600),
            "dshot:din=0:dshot_rate=600",
            "dshot=cmd:throttle:checksum:errors",
        );
        let crc = |c: u32| format!("Calc CRC: {c:04} TXed CRC:{c:04}");
        let expected = [
            "0048".into(),
            crc(6),
            "1046".into(),
            crc(7),
            "2047".into(),
            crc(14),
            "0000".into(),
            crc(0),
            "1000".into(),
            "Calc CRC: 0010 TXed CRC:0011".into(),
            "CRC INVALID".into(),
        ];
        assert_eq!(got, expected);
    })
}

#[test]
fn dcc() -> TestResult {
    use programs::dcc;
    let bits = [
        dcc::packet(&[0x03, 0x66]),
        dcc::packet(&[0xC1, 0x2C, 0x3F, 0xD1]),
        dcc::packet(&[0xFF, 0x00]),
        dcc::packet(&[0xFF, 0x00]),
    ]
    .concat();
    let words = dcc::pack(&bits);
    let program = dcc::tx();
    Harness::with_chip(|mut h| {
        h.load(&program);
        // One step a clock: steps of 2 us are 500,000 samples/s.
        h.configure(
            0,
            &program,
            SmSetup {
                clkdiv: 0,
                pins: Pins {
                    set_base: 8,
                    ..Pins::default()
                },
            },
        );
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        h.feed(0, &words, |_| {});
        h.ticks(words.len() * 32 * 100);
        let got = judge("dcc", &line.borrow(), 500_000, "dcc:data=0", "dcc");
        // What the decoder makes of the packets, without the bits.
        let frame = ["0", "1", "Start Packet", "Start Databyte", "Stop Packet"];
        let read: Vec<&str> = got
            .iter()
            .map(String::as_str)
            .filter(|a| {
                !frame.contains(a)
                    && !a.contains("sync in progress")
                    && !a.starts_with("Preamble")
                    && !a.starts_with("Samplerate")
            })
            .collect();
        let expected = [
            "3",
            "Multi Function Decoder with 7 bit address",
            "Basis Speed and Direction Instruction 28 speed step mode (CV#29=1)",
            "Forward Speed: 9 / 28",
            "Checksum: OK",
            "300",
            "Multi Function Decoder with 14 bit address",
            "128 Speed Step Control - Instruction",
            "Forward Speed: 80 / 126",
            "Checksum: OK",
            "Idle",
            "Checksum: OK",
            "Idle",
            "Checksum: OK",
        ];
        assert_eq!(read, expected);
        assert_eq!(
            got.iter()
                .filter(|a| a.starts_with("Preamble: 14 bits"))
                .count(),
            4
        );
    })
}

/// SAE J2716 CRC, written from the standard (x^4 + x^3 + x^2 + 1, seed 5,
/// one extra zero nibble): `crc = crc * x^4 + nibble`.
fn j2716_crc(data: &[u8]) -> u8 {
    let times_x4 = |c: u8| {
        let mut v = u16::from(c) << 4;
        for bit in (4..8).rev() {
            if v >> bit & 1 == 1 {
                v ^= 0b11101 << (bit - 4);
            }
        }
        v as u8
    };
    let crc = data.iter().fold(5u8, |c, &d| times_x4(c) ^ d);
    times_x4(crc)
}

#[test]
fn sent() -> TestResult {
    use programs::sent;
    let data = [
        [1u8, 2, 3, 4, 5, 6],
        [15, 0, 15, 0, 9, 12],
        [0, 0, 0, 0, 0, 0],
        [7, 7, 7, 7, 7, 7],
    ];
    let program = sent::tx();
    Harness::with_chip(|mut h| {
        h.load(&program);
        // 3 clocks a tick: 1 M samples/s is a 3 us tick.
        h.configure(
            0,
            &program,
            SmSetup {
                clkdiv: 2,
                pins: Pins {
                    set_base: 8,
                    ..Pins::default()
                },
            },
        );
        h.exec(0, instr!(set(pins, 1)));
        let line = h.capture(vec![Probe::output(0)]);
        for (i, d) in data.iter().enumerate() {
            let status = i as u8;
            // The last frame's CRC is wrong: the decoder must see it.
            let crc = j2716_crc(d) ^ u8::from(i == data.len() - 1);
            let mut n = [status, 0, 0, 0, 0, 0, 0, crc];
            n[1..7].copy_from_slice(d);
            h.write(Reg::txf(0), sent::frame(n));
        }
        h.enable(1);
        h.ticks(3 * 5 * (56 + 8 * 27) + 600);
        let got = judge(
            "sent",
            &line.borrow(),
            1_000_000,
            "dsl_sent:data=0:pausePulse=off",
            "dsl_sent",
        );
        // Each nibble is 12 + n ticks of 3 us, the calibration pulse 56.
        let mut expected = Vec::new();
        for (i, d) in data.iter().enumerate() {
            let crc = j2716_crc(d) ^ u8::from(i == data.len() - 1);
            let us = |n: u8| format!("{}.0µs", 3 * (12 + u32::from(n)));
            expected.extend(["168.0µs".to_string(), "Calibration Pulse".into()]);
            expected.extend([us(i as u8), format!("Status&Communication 0x{i:X}")]);
            for (k, &n) in d.iter().enumerate() {
                expected.extend([us(n), format!("DATA_{k} 0x{n:X}")]);
            }
            expected.extend([us(crc), format!("Checksum 0x{crc:X}")]);
        }
        expected.push(format!(
            "CRC_ERROR (0x{:X}/0x{:X})",
            j2716_crc(&data[3]) ^ 1,
            j2716_crc(&data[3])
        ));
        assert_eq!(got, expected);
    })
}

#[test]
fn ppm() -> TestResult {
    use programs::ppm;
    let channels = [1000, 1500, 1900, 1200, 1100, 1800];
    let mut words = ppm::frame(&channels, 300, 22_500);
    words.extend(ppm::frame(&channels, 300, 22_500));
    words.extend(ppm::frame(&channels, 300, 22_500));
    let program = ppm::tx(false);
    Harness::with_chip(|mut h| {
        h.load(&program);
        // One step a clock: 1 us steps are 1 M samples/s.
        h.configure(
            0,
            &program,
            SmSetup {
                clkdiv: 0,
                pins: Pins {
                    set_base: 8,
                    ..Pins::default()
                },
            },
        );
        h.exec(0, instr!(set(pins, 1)));
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        h.feed(0, &words, |_| {});
        h.ticks(22_500 + 1000);
        let got = judge("ppm", &line.borrow(), 1_000_000, "ppm:data=0", "ppm");
        let mut frame: Vec<String> = channels
            .iter()
            .enumerate()
            .map(|(i, c)| format!("CH{} {c} us", i + 1))
            .collect();
        let sync = 22_500 - channels.iter().sum::<u32>();
        let expected: Vec<String> = (1..=2)
            .flat_map(|n| {
                let mut f = frame.clone();
                f.extend([format!("FRAME {n} (6 ch)"), format!("SYNC {sync} us")]);
                f
            })
            .collect();
        // The third frame's last channel ends with the next frame's pulse.
        frame.truncate(5);
        assert_eq!(got, [expected, frame].concat());
    })
}
