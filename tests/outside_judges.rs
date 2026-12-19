//! Outside judges for the programs that sigrok's own decoders do not
//! cover: community sigrok decoders, each fetched at a pinned commit by
//! `scripts/outside_decoders.sh` (into `target/outside-decoders`, or
//! `$OUTSIDE_DECODERS`) and loaded with `SIGROKDECODE_DIR`. They share no
//! code with ferisc; they are other people's code, run as test tools only.
//!
//! As in `tests/sigrok.rs`, each test records pads once per system clock
//! into a raw logic capture and declares the sample rate that turns the
//! test's step rate back into the protocol's real one.

use ferisc::config::Pins;
use ferisc::{instr, programs};
use ferisc_test::Chip;
use ferisc_test::harness::{Harness, SmSetup, reg};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::sync::OnceLock;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn with_chip(f: impl FnOnce(Harness<'_>)) -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    f(Harness::new(chip));
    Ok(())
}

/// Sets input GPIO `8 + n` (`ui_in` bit `3 + n`).
fn drive(chip: &mut Chip<'_>, n: u8, level: bool) {
    let bit = 1 << (3 + n);
    chip.ui_in = if level {
        chip.ui_in | bit
    } else {
        chip.ui_in & !bit
    };
}

fn out_pin(chip: &Chip<'_>, n: u8) -> bool {
    chip.uo_out >> n & 1 == 1
}

/// Queues `words` on TX FIFO `sm`, waiting while it is full; `idle` runs
/// after each word and on every wait.
fn feed(h: &mut Harness<'_>, sm: u8, words: &[u32], mut idle: impl FnMut(&mut Harness<'_>)) {
    for &w in words {
        while h.read(reg::FSTAT) >> (16 + sm) & 1 == 1 {
            h.ticks(20);
            idle(h);
        }
        h.write(reg::txf(sm), w);
        idle(h);
    }
}

type Probe = Box<dyn Fn(&Chip<'_>) -> bool>;

/// Output GPIO `8 + n`.
fn output(n: u8) -> Probe {
    Box::new(move |chip| out_pin(chip, n))
}

/// Records `probes` (sigrok channels 0 up) after every rising edge.
fn capture(h: &mut Harness<'_>, probes: Vec<Probe>) -> Rc<RefCell<Vec<u8>>> {
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        let byte = probes
            .iter()
            .enumerate()
            .fold(0u8, |b, (i, p)| b | u8::from(p(chip)) << i);
        sink.borrow_mut().push(byte);
    }));
    samples
}

/// The fetched decoders, fetching them on first use.
fn decoders() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = std::env::var_os("OUTSIDE_DECODERS")
            .map_or_else(|| root.join("target/outside-decoders"), PathBuf::from);
        if !dir.join("pdm/pd.py").exists() {
            let status = Command::new("bash")
                .arg(root.join("scripts/outside_decoders.sh"))
                .env("OUT", &dir)
                .status()
                .expect("scripts/outside_decoders.sh");
            assert!(status.success(), "fetching the outside decoders");
        }
        dir
    })
}

/// Runs `sigrok-cli`, with the outside decoders, on a capture with the
/// decoder stack `stack` and returns the text of the annotations
/// `annotations` selects, in order.
fn judge(
    name: &str,
    samples: &[u8],
    samplerate: u64,
    stack: &str,
    annotations: &str,
) -> Vec<String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("outside");
    std::fs::create_dir_all(&dir).expect("capture directory");
    let file = dir.join(format!("{name}.bin"));
    std::fs::write(&file, samples).expect("capture file");
    // Through a session file: some of these decoders read the sample rate
    // when they start, which a raw input only gives them later.
    let session = file.with_extension("sr");
    let input = format!("binary:numchannels=8:samplerate={samplerate}");
    let convert = Command::new("sigrok-cli")
        .args(["-I", &input, "-i"])
        .arg(&file)
        .arg("-o")
        .arg(&session)
        .output()
        .expect("sigrok-cli: run the tests in `nix develop .#sim`");
    assert!(
        convert.status.success(),
        "sigrok-cli: {}",
        String::from_utf8_lossy(&convert.stderr)
    );
    let mut cmd = Command::new("sigrok-cli");
    cmd.env("SIGROKDECODE_DIR", decoders())
        .env("PYTHONIOENCODING", "utf-8");
    // SciPy for the PDM decoder, from `nix develop .#sim`.
    if let Some(scipy) = std::env::var_os("SIGROK_SCIPY") {
        cmd.env("PYTHONPATH", scipy);
    }
    let out = cmd
        .arg("-i")
        .arg(&session)
        .args(["-P", stack, "-A", annotations])
        .output()
        .expect("sigrok-cli");
    assert!(
        out.status.success(),
        "sigrok-cli: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).expect("UTF-8 annotations");
    if std::env::var_os("SIGROK_SHOW").is_some() {
        println!("{name}:\n{text}");
    }
    // Annotations only: some decoders also print to standard output.
    let decoder = stack.split(':').next().unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            l.split_once(": ").filter(|(who, _)| {
                who.strip_prefix(decoder)
                    .is_some_and(|n| n.starts_with('-'))
            })
        })
        .map(|(_, a)| a.to_string())
        .collect()
}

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
    with_chip(|mut h| {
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
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        for f in frames {
            h.write(reg::txf(0), f);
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
    with_chip(|mut h| {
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
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        feed(&mut h, 0, &words, |_| {});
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
    with_chip(|mut h| {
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
        let line = capture(&mut h, vec![output(0)]);
        for (i, d) in data.iter().enumerate() {
            let status = i as u8;
            // The last frame's CRC is wrong: the decoder must see it.
            let crc = j2716_crc(d) ^ u8::from(i == data.len() - 1);
            let mut n = [status, 0, 0, 0, 0, 0, 0, crc];
            n[1..7].copy_from_slice(d);
            h.write(reg::txf(0), sent::frame(n));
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
    with_chip(|mut h| {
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
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        feed(&mut h, 0, &words, |_| {});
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

#[test]
fn mil_std_1553() -> TestResult {
    use programs::mil1553;
    let (tx, rx) = (mil1553::tx(10), mil1553::rx(10));
    // A bus controller to terminal 5, subaddress 1, two words; a status
    // word; a transmit command from terminal 9 and its answer.
    let words = [
        (true, mil1553::command(5, false, 1, 2)),
        (false, 0x1234),
        (false, 0xFFFE),
        (true, 5 << 11),
        (true, mil1553::command(9, true, 3, 1)),
        (false, 0x0000),
    ];
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        // 3 clocks a step, 10 steps a half bit: 1 Mbit/s at 60 MHz.
        h.configure(
            0,
            &tx,
            SmSetup {
                clkdiv: 2,
                pins: Pins {
                    out_base: 8,
                    set_base: 8,
                    ..Pins::default()
                },
            },
        );
        h.configure(
            1,
            &rx,
            SmSetup {
                clkdiv: 2,
                pins: Pins {
                    in_base: 8,
                    jmp_pin: 8,
                    ..Pins::default()
                },
            },
        );
        // The bus: the positive output (GPIO 9) to the receiver's positive
        // input (GPIO 8), the negative one (GPIO 8) to GPIO 9.
        h.external = Some(Box::new(|chip, _| {
            let (positive, negative) = (out_pin(chip, 1), out_pin(chip, 0));
            drive(chip, 0, positive);
            drive(chip, 1, negative);
        }));
        let bus = capture(&mut h, vec![output(1)]);
        h.enable(0b11);
        h.ticks(50);
        let fifo: Vec<u32> = words.iter().map(|&(c, d)| mil1553::word(c, d)).collect();
        feed(&mut h, 0, &fifo[..4], |_| {});
        h.ticks(20 * 60 * 5);
        feed(&mut h, 0, &fifo[4..], |_| {});
        h.ticks(20 * 60 * 3);
        let mut got = Vec::new();
        while h.read(reg::FSTAT) >> 9 & 1 == 0 {
            got.push(mil1553::decode(h.read(reg::rxf(1))));
        }
        let expected: Vec<mil1553::Word> = words
            .iter()
            .map(|&(command, data)| mil1553::Word {
                command,
                data,
                parity_ok: true,
            })
            .collect();
        assert_eq!(got, expected, "the receiver");
        // The decoder reads the positive line: sync type, 16 bits, parity
        // (it would say "parity error"), and the command word's fields.
        let judged = judge(
            "mil1553",
            &bus.borrow(),
            60_000_000,
            "mil1553:DP=0:language=en",
            "mil1553",
        );
        let expected = [
            "CW: 0x2822",
            " to TD5 for reception 2 DW",
            "DW: 0x1234",
            "№:1",
            "DW: 0xFFFE",
            "№:2",
            // A status word has a command sync: the decoder takes it for a
            // command with a mode code.
            "CW: 0x2800",
            " to TD5 error code of command",
            "CW: 0x4C61",
            " from TD9 for transmit 1 DW",
            "DW: 0x0000",
            "№:1",
        ];
        assert_eq!(judged, expected);
    })
}

/// An N64 or GameCube controller on the Joybus line, as in
/// `tests/protocols/pulse_coded.rs`: it reads the console's command and
/// answers it.
struct JoybusPad {
    us: u64,
    line: bool,
    fell: u64,
    bits: Vec<bool>,
    /// Levels to drive (true: low) until a clock.
    schedule: std::collections::VecDeque<(bool, u64)>,
}

impl JoybusPad {
    fn answer(command: u32) -> Vec<u8> {
        match command {
            0x00 => vec![0x05, 0x00, 0x02],
            0x01 => vec![0x80, 0x10, 0x7F, 0x81],
            0x40_0300 => vec![0x01, 0x80, 0x80, 0x80, 0x7F, 0x7F, 0x10, 0x20],
            other => panic!("unexpected command {other:x}"),
        }
    }

    /// One clock: the console's level (true: it pulls low); returns true
    /// when the controller pulls low.
    fn clock(&mut self, cycle: u64, console_low: bool) -> bool {
        while self
            .schedule
            .front()
            .is_some_and(|&(_, until)| cycle >= until)
        {
            self.schedule.pop_front();
        }
        if let Some(&(low, _)) = self.schedule.front() {
            return low;
        }
        let line = !console_low;
        if !line && self.line {
            self.fell = cycle;
        }
        if line && !self.line {
            self.bits.push(cycle - self.fell < 2 * self.us);
            let first = self
                .bits
                .iter()
                .take(8)
                .fold(0u32, |v, &b| v << 1 | u32::from(b));
            let len = if self.bits.len() >= 8 && first == 0x40 {
                24
            } else {
                8
            };
            if self.bits.len() == len + 1 {
                let command = self.bits[..len]
                    .iter()
                    .fold(0u32, |v, &b| v << 1 | u32::from(b));
                self.bits.clear();
                let mut t = cycle + 2 * self.us;
                for byte in Self::answer(command) {
                    for i in (0..8).rev() {
                        let low = if byte >> i & 1 == 1 { 1 } else { 3 };
                        self.schedule.push_back((false, t));
                        t += low * self.us;
                        self.schedule.push_back((true, t));
                        t += (4 - low) * self.us;
                    }
                }
                self.schedule.push_back((false, t));
                self.schedule.push_back((true, t + 2 * self.us));
                self.schedule.push_back((false, t + 3 * self.us));
            }
        }
        self.line = line;
        false
    }
}

#[test]
fn joybus() -> TestResult {
    use programs::joybus;
    let program = joybus::host();
    let pad = Rc::new(RefCell::new(JoybusPad {
        us: 60,
        line: true,
        fell: 0,
        bits: Vec::new(),
        schedule: Default::default(),
    }));
    with_chip(|mut h| {
        h.load(&program);
        // The line on GPIO 0; steps of 0.5 us (CLKDIV 29): 60 M samples/s.
        h.configure(
            0,
            &program,
            SmSetup {
                clkdiv: 29,
                pins: Pins {
                    out_base: 0,
                    set_base: 0,
                    in_base: 0,
                    ..Pins::default()
                },
            },
        );
        h.external = Some(Box::new(move |chip, cycle| {
            let console_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            let pad_low = pad.borrow_mut().clock(cycle, console_low);
            chip.uio_in = (chip.uio_in & !1) | u8::from(!(console_low || pad_low));
        }));
        let line = capture(
            &mut h,
            vec![Box::new(|chip: &Chip<'_>| chip.uio_in & 1 == 1)],
        );
        h.enable(0b01);
        for (command, bits, bytes) in [joybus::N64_INFO, joybus::N64_STATE, joybus::GAMECUBE_POLL] {
            for w in joybus::command(command, bits, bytes) {
                h.write(reg::txf(0), w);
            }
            for _ in 0..bytes {
                let mut tries = 0;
                while h.read(reg::FSTAT) >> 8 & 1 == 1 {
                    h.ticks(500);
                    tries += 1;
                    assert!(tries < 1000, "no answer to {command:x}");
                }
                h.read(reg::rxf(0));
            }
            h.ticks(60 * 50);
        }
        // The console's commands and the controller's answers, by bytes.
        let got = judge(
            "joybus",
            &line.borrow(),
            60_000_000,
            "joybus:si=0",
            "joybus=command:command_data_byte:response_data_byte:stop_bit:error",
        );
        let data = |bytes: &[u8]| {
            bytes
                .iter()
                .map(|b| format!("Data: 0x{b:02X}"))
                .collect::<Vec<_>>()
        };
        let expected = [
            vec!["Command: Info".into(), "Stop".into()],
            data(&JoybusPad::answer(0x00)),
            vec![
                "Stop".into(),
                "Command: Controller State".into(),
                "Stop".into(),
            ],
            data(&JoybusPad::answer(0x01)),
            vec!["Stop".into(), "Command: Short Poll".into()],
            data(&[0x03, 0x00]),
            vec!["Stop".into()],
            data(&JoybusPad::answer(0x40_0300)),
            vec!["Stop".into()],
        ]
        .concat();
        assert_eq!(got, expected);
    })
}

#[test]
fn hdlc() -> TestResult {
    use programs::hdlc;
    let program = hdlc::tx();
    let payloads: [&[u8]; 3] = [
        b"123456789",
        &[0xFF, 0xFF, 0x7E, 0x00, 0xF8],
        &[0x03, 0x3F, 0x00, 0x55],
    ];
    with_chip(|mut h| {
        h.load(&program);
        // 25 clocks a step, 4 steps a bit: 100 samples a bit.
        h.configure(
            0,
            &program,
            SmSetup {
                clkdiv: 24,
                pins: Pins {
                    out_base: 8,
                    set_base: 8,
                    ..Pins::default()
                },
            },
        );
        h.exec(0, instr!(set(pins, 1)));
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        for payload in payloads {
            h.write(reg::txf(0), 8 * payload.len() as u32 - 1);
            // First bit at the bottom: bytes little end first.
            for chunk in payload.chunks(4) {
                let mut word = [0; 4];
                word[..chunk.len()].copy_from_slice(chunk);
                h.write(reg::txf(0), u32::from_le_bytes(word));
            }
            h.ticks(100 * (payload.len() * 10 + 60));
        }
        // The program sends no clock: the test recovers one from the data,
        // every edge being a bit boundary (stuffing keeps them coming): high
        // for the middle half of each bit, so both its edges are far from
        // the data's.
        let data: Vec<bool> = line.borrow().iter().map(|&s| s & 1 == 1).collect();
        let mut anchor = 0;
        let lines: Vec<u8> = data
            .iter()
            .enumerate()
            .map(|(i, &d)| {
                if i > 0 && d != data[i - 1] {
                    anchor = i;
                }
                let clk = (25..75).contains(&((i - anchor) % 100));
                u8::from(clk) | u8::from(d) << 1
            })
            .collect();
        // The idle ones between frames read as an abort. A frame shows when
        // its closing flag comes: flags, the transfer
        // and its CRC-16 (the decoder would add "BAD CRC!"), the payload.
        let got = judge(
            "hdlc",
            &lines,
            1_000_000,
            "hdlc:clk=0:data=1:cpol=0",
            "hdlc=data-type:warning:transfer",
        );
        let mut expected = vec!["FLAG".to_string()];
        for (i, payload) in payloads.iter().enumerate() {
            if i > 0 {
                expected.extend(["ABORT".into(), "FLAG".into()]);
            }
            let bytes: Vec<String> = payload.iter().map(|b| format!("{b:02X}")).collect();
            expected.extend([
                "FLAG".into(),
                "TRANSFER".into(),
                "CRC".into(),
                bytes.join(" "),
            ]);
        }
        assert_eq!(got, expected);
    })
}

/// A smart card on the I/O line, counting card clocks (372 an etu), as in
/// `tests/protocols/serial.rs` without the error signalling: it answers
/// the `n`th character it receives with the bytes of `script`.
struct Card {
    t: u64,
    clk: bool,
    line: bool,
    rx: Option<(u64, Vec<bool>)>,
    rx_blocked_until: u64,
    received: Vec<u8>,
    script: std::collections::VecDeque<(usize, Vec<u8>)>,
    queue: std::collections::VecDeque<u8>,
    tx: Option<(u64, [bool; 10])>,
    tx_ready_at: u64,
}

const ETU: u64 = 372;

impl Card {
    /// One system clock: `reader` is the reader's drive (None when it lets
    /// go), `clk` the CLK pin. Returns the line.
    fn clock(&mut self, reader: Option<bool>, clk: bool) -> bool {
        if clk && !self.clk {
            self.t += 1;
            self.card_clock();
        }
        self.clk = clk;
        let card_low = self.tx.is_some_and(|(start, bits)| {
            let k = (self.t - start) / ETU;
            k < 10 && !bits[k as usize]
        });
        self.line = !(card_low || reader == Some(false));
        self.line
    }

    fn card_clock(&mut self) {
        let t = self.t;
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
                self.received.push(byte);
                if self
                    .script
                    .front()
                    .is_some_and(|(n, _)| *n == self.received.len())
                {
                    let (_, bytes) = self.script.pop_front().unwrap();
                    self.queue.extend(bytes);
                }
                self.rx = None;
                self.rx_blocked_until = start + 12 * ETU;
                // 16 etu between start bits in opposite directions.
                self.tx_ready_at = self.tx_ready_at.max(start + 16 * ETU);
            }
        }
        if self.tx.is_none() && self.rx.is_none() && t >= self.tx_ready_at && self.line {
            if let Some(byte) = self.queue.pop_front() {
                let mut bits = [false; 10];
                for i in 0..8 {
                    bits[1 + i] = byte >> i & 1 == 1;
                }
                bits[9] = byte.count_ones() % 2 == 1;
                self.tx = Some((t, bits));
            }
        }
        if let Some((start, _)) = self.tx
            && t == start + 12 * ETU
        {
            self.tx = None;
            self.tx_ready_at = t;
            self.rx_blocked_until = t;
        }
    }
}

#[test]
fn iso7816_t0() -> TestResult {
    use programs::{clock, iso7816};
    // CLK at 30 MHz (clock::square(1, 1) at CLKDIV 0), an etu of 372 card
    // clocks is 744 clocks: 24 steps of 31 clocks (CLKDIV 30).
    let (reader, clk) = (iso7816::reader(24), clock::square(1, 1));
    // SELECT (00 A4 04 00 02), the procedure byte (A4: send the data), the
    // data (3F 00), the status 90 00.
    let card = Rc::new(RefCell::new(Card {
        t: 0,
        clk: false,
        line: true,
        rx: None,
        rx_blocked_until: 0,
        received: Vec::new(),
        script: [(5, vec![0xA4]), (7, vec![0x90, 0x00])].into(),
        queue: Default::default(),
        tx: None,
        tx_ready_at: 0,
    }));
    let model = card.clone();
    with_chip(|mut h| {
        h.load_into(0b01, &reader);
        h.load_into(0b10, &clk);
        h.configure(
            0,
            &reader,
            SmSetup {
                clkdiv: 30,
                pins: Pins {
                    out_base: 0,
                    set_base: 0,
                    in_base: 0,
                    jmp_pin: 0,
                    ..Pins::default()
                },
            },
        );
        h.configure(
            1,
            &clk,
            SmSetup {
                clkdiv: 0,
                pins: Pins {
                    side_base: 8,
                    ..Pins::default()
                },
            },
        );
        h.exec(0, instr!(set(pins, 1)));
        h.external = Some(Box::new(move |chip, _| {
            let reader = (chip.uio_oe & 1 == 1).then_some(chip.uio_out & 1 == 1);
            let line = model.borrow_mut().clock(reader, chip.uo_out & 1 == 1);
            chip.uio_in = (chip.uio_in & !1) | u8::from(line);
        }));
        let lines = capture(
            &mut h,
            vec![output(0), Box::new(|chip: &Chip<'_>| chip.uio_in & 1 == 1)],
        );
        h.enable(0b11);
        let etu = 744;
        let header = [0x00, 0xA4, 0x04, 0x00, 0x02].map(iso7816::send);
        feed(&mut h, 0, &header, |_| {});
        feed(&mut h, 0, &[iso7816::RECEIVE], |_| {});
        h.ticks(40 * etu);
        feed(&mut h, 0, &[0x3F, 0x00].map(iso7816::send), |_| {});
        feed(&mut h, 0, &[iso7816::RECEIVE, iso7816::RECEIVE], |_| {});
        h.ticks(100 * etu);
        let mut got = Vec::new();
        while h.read(reg::FSTAT) >> 8 & 1 == 0 {
            got.push(iso7816::received(h.read(reg::rxf(0))));
        }
        assert_eq!(
            card.borrow().received,
            [0x00, 0xA4, 0x04, 0x00, 0x02, 0x3F, 0x00]
        );
        assert_eq!(got, [Ok(0xA4), Ok(0x90), Ok(0x00)]);
        assert_eq!(
            card.borrow().received,
            [0x00, 0xA4, 0x04, 0x00, 0x02, 0x3F, 0x00]
        );
        // The decoder counts 372 card clocks an etu on CLK and checks each
        // character's parity (it would say "CHKSUM ERROR"): the header,
        // the procedure byte, the data, the status, as one T=0 command.
        let judged = judge(
            "iso7816",
            &lines.borrow(),
            60_000_000,
            "dsl_iso7816:clk=0:data=1:protocol=T=0:starts_with_atr=false",
            "dsl_iso7816",
        );
        let bytes = [0x00, 0xA4, 0x04, 0x00, 0x02, 0xA4, 0x3F, 0x00, 0x90, 0x00]
            .map(|b: u8| format!("{b:#x}"));
        assert_eq!(
            judged,
            [&bytes[..], &["T=0".into(), "APDU".into()]].concat()
        );
    })
}

#[test]
fn arinc_429() -> TestResult {
    use programs::arinc429;
    let program = arinc429::tx(30);
    let fields = [
        (0o203, 0, 0x2_3456, 3),
        (0o310, 2, 0x7_FFFF, 0),
        (0o001, 1, 0, 1),
        (0o377, 3, 0x5_0001, 2),
    ];
    let mut words: Vec<u32> = fields
        .iter()
        .map(|&(l, s, d, m)| arinc429::word(l, s, d, m))
        .collect();
    // The last word again with a data bit flipped: a parity error.
    words.push(words[3] ^ 1 << 12);
    with_chip(|mut h| {
        h.load(&program);
        // HI-A on GPIO 8, HI-B on GPIO 9: half bits of 30 steps at CLKDIV 9
        // are 100 kbit/s at 60 MHz.
        h.configure(
            0,
            &program,
            SmSetup {
                clkdiv: 9,
                pins: Pins {
                    set_base: 8,
                    ..Pins::default()
                },
            },
        );
        h.exec(0, instr!(set(pins, 0)));
        let lines = capture(&mut h, vec![output(0), output(1)]);
        for &w in &words {
            h.write(reg::txf(0), w);
        }
        h.enable(1);
        h.ticks(words.len() * 36 * 600 + 2000);
        // The decoder counts HI-A and HI-B pulses and checks the odd parity.
        // It shows the data and SSM fields in wire order (first bit at the
        // top), the reverse of the standard's bit numbering.
        let got = judge(
            "arinc429",
            &lines.borrow(),
            60_000_000,
            "arinc429:A=0:B=1",
            "arinc429=label:sdi:data:ssm:parity",
        );
        let wire = |v: u32, bits: u32| v.reverse_bits() >> (32 - bits);
        let mut expected: Vec<String> = [&fields[..], &[(0o377, 3, 0x5_0001 ^ 1 << 2, 2)]]
            .concat()
            .iter()
            .flat_map(|&(l, s, d, m)| {
                [
                    format!("LABEL: 0o{l:o}"),
                    format!("SDI: {s}"),
                    format!("DATA: {:#x}", wire(d, 19)),
                    format!("SSM: {}", wire(u32::from(m), 2)),
                    "PARITY OK".into(),
                ]
            })
            .collect();
        *expected.last_mut().unwrap() = "PARITY ERR".into();
        assert_eq!(got, expected);
    })
}

#[test]
fn hx711() -> TestResult {
    use programs::hx711;
    let values: [i32; 4] = [123_456, -1, 8_388_607, -8_388_608];
    for pulses in [
        hx711::CHANNEL_A_128,
        hx711::CHANNEL_B_32,
        hx711::CHANNEL_A_64,
    ] {
        let program = hx711::read(pulses, 2, 2);
        with_chip(|mut h| {
            h.load(&program);
            // PD_SCK on GPIO 9, DOUT on GPIO 8; 30 clocks a step (CLKDIV
            // 29): pulses 1 us high, 1.5 us low at 60 MHz.
            let pins = Pins {
                side_base: 9,
                in_base: 8,
                ..Pins::default()
            };
            h.configure(0, &program, SmSetup { clkdiv: 29, pins });
            // The chip, as in `tests/protocols/sensors.rs`: DOUT low when a
            // conversion is ready, a bit out on each rising PD_SCK, high
            // again after the 25th pulse; the next conversion 2 ms after the
            // reading (the decoder ends a reading after 1 ms without pulses).
            let gap = 120_000;
            let (mut sck, mut n, mut low_for, mut next, mut ready_at) =
                (false, 0usize, 0u64, 0usize, gap);
            let mut dout = true;
            h.external = Some(Box::new(move |chip, t| {
                let now = out_pin(chip, 1);
                if now && !sck {
                    n += 1;
                    dout = n <= 24 && values[next] >> (24 - n) & 1 == 1 || n > 24;
                }
                low_for = if now { 0 } else { low_for + 1 };
                if n >= 25 && low_for > 1000 {
                    n = 0;
                    next += 1;
                    ready_at = t + gap;
                }
                if n == 0 && next < values.len() && t >= ready_at {
                    dout = false;
                }
                sck = now;
                drive(chip, 0, dout);
            }));
            let lines = capture(
                &mut h,
                vec![
                    Box::new(|chip: &Chip<'_>| chip.ui_in >> 3 & 1 == 1),
                    output(1),
                ],
            );
            h.enable(1);
            h.ticks(5 * gap as usize);
            let got = judge(
                &format!("hx711_{pulses}"),
                &lines.borrow(),
                60_000_000,
                "hx711:dout=0:sck=1:inter_pulse_ms=1",
                "hx711=conversion:warning:powerdown",
            );
            // The decoder samples DOUT on each falling PD_SCK, warns about
            // a pulse over 60 us (power-down), and reads the next channel
            // and gain from the pulse count.
            let next = match pulses {
                hx711::CHANNEL_A_128 => "A-128",
                hx711::CHANNEL_B_32 => "B-32",
                _ => "A-64",
            };
            let (channel, gain) = next.split_once('-').unwrap();
            let expected: Vec<String> = values
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let now = if i == 0 { "A-128" } else { next };
                    format!(
                        "{now}: {v} (0x{:06X})  Next: Channel {channel} Gain {gain}",
                        v & 0xFF_FFFF
                    )
                })
                .collect();
            assert_eq!(got, expected, "{pulses} pulses");
            let mut read = Vec::new();
            while h.read(reg::FSTAT) >> 8 & 1 == 0 {
                read.push(hx711::value(h.read(reg::rxf(0))));
            }
            assert_eq!(read, values, "{pulses} pulses: the program's readings");
        })?;
    }
    Ok(())
}

#[test]
fn spacewire() -> TestResult {
    use programs::{parallel, spacewire, spacewire::Char};
    // D on GPIO 8, S on GPIO 9 from parallel::out: 2 Mbit/s, 30 clocks a
    // bit. The judge syncs on the first NULL.
    let program = parallel::out(2, 30);
    let chars = [
        Char::Null,
        Char::Null,
        Char::Fct,
        Char::Data(0x00),
        Char::Data(0xA5),
        Char::Data(0xFF),
        Char::Eop,
        Char::Null,
        Char::Data(0x3C),
        Char::Eep,
        Char::Null,
    ];
    with_chip(|mut h| {
        h.load(&program);
        h.configure(
            0,
            &program,
            SmSetup {
                clkdiv: 0,
                pins: Pins {
                    out_base: 8,
                    ..Pins::default()
                },
            },
        );
        let lines = capture(&mut h, vec![output(0), output(1)]);
        h.enable(1);
        feed(&mut h, 0, &spacewire::words(&chars), |_| {});
        h.ticks(16 * 30 * 9);
        // Characters and control codes, with each parity checked (a "Parity
        // Error" warning otherwise). The judge syncs on the first NULL and
        // then shows a NULL as ESC, FCT and NULL; it shows a character once
        // the next one starts, so the last FCT stays unread.
        let got = judge(
            "spacewire",
            &lines.borrow(),
            60_000_000,
            "dsl_spacewire:data=0:strobe=1",
            "dsl_spacewire=ctrl-char:data-char:code:time:warning",
        );
        let expected = [
            "NULL", "ESC", "FCT", "NULL", "FCT", "0x00", "0xa5", "0xff", "EOP", "ESC", "FCT",
            "NULL", "0x3c", "EEP", "ESC",
        ];
        assert_eq!(got, expected);
    })
}

/// Level of bidirectional GPIO `n` (0 to 7): what the chip drives when its
/// output is enabled, else what the device models put on `uio_in`.
fn pad(n: u8) -> Probe {
    Box::new(move |chip| {
        if chip.uio_oe >> n & 1 == 1 {
            chip.uio_out >> n & 1 == 1
        } else {
            chip.uio_in >> n & 1 == 1
        }
    })
}

/// First-order sigma-delta of a constant `level` (-1 to 1): `n` bits.
fn pdm_bits(level: f64, n: usize) -> Vec<bool> {
    let mut acc = 0.0;
    (0..n)
        .map(|_| {
            let bit = acc >= 0.0;
            acc += level - if bit { 1.0 } else { -1.0 };
            bit
        })
        .collect()
}

/// The level (-1 to 1) a stream of PDM bits ('0', '1') stands for.
fn pdm_level(bits: &str) -> f64 {
    2.0 * bits.chars().filter(|&c| c == '1').count() as f64 / bits.len() as f64 - 1.0
}

#[test]
fn pdm_microphone() -> TestResult {
    use programs::pdm;
    // A PDM microphone at a constant level of 0.4: clock on GPIO 8 from
    // pdm::mic, data on input GPIO 8, its next bit put out as the clock
    // falls. The community PDM decoder reads a bit at every rising edge
    // (its own amplitude filter is not used: with this SciPy it filters
    // each block of 10 bits alone, and its values follow the edges of the
    // block, not the level).
    let program = pdm::mic();
    let level = 0.4;
    let bits = pdm_bits(level, 32 * 400);
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { side_base: 8, in_base: 8, ..Pins::default() } });
        let (list, mut next, mut clock) = (bits.clone(), 0usize, false);
        h.external = Some(Box::new(move |chip, _| {
            let c = out_pin(chip, 0);
            if clock && !c {
                drive(chip, 0, list.get(next).copied().unwrap_or(false));
                next += 1;
            }
            clock = c;
        }));
        let lines = capture(&mut h, vec![output(0), Box::new(|chip: &Chip<'_>| chip.ui_in >> 3 & 1 == 1)]);
        h.enable(1);
        let mut words = Vec::new();
        for _ in 0..30 {
            h.ticks(8 * 32);
            while h.read(reg::FSTAT) >> 8 & 1 == 0 {
                words.push(h.read(reg::rxf(0)));
            }
        }
        let stream: Vec<char> = words.iter().flat_map(|&w| (0..32).rev().map(move |i| if w >> i & 1 == 1 { '1' } else { '0' })).collect();
        let seen = judge("pdm_mic_bits", &lines.borrow(), 15_000_000, "pdm:clk=0:dat=1", "pdm=right_bit");
        let seen: String = seen.concat();
        let stream: String = stream.into_iter().collect();
        assert!(stream.len() >= 32 * 20, "{} bits read", stream.len());
        assert!(seen.contains(&stream[..32 * 20]), "program bits not in the judge's:\n{}\n{}", &stream[..96], &seen[..96.min(seen.len())]);
        let at = seen.find(&stream[..32 * 20]).expect("checked above");
        let measured = pdm_level(&seen[at..at + stream.len()]);
        assert!((measured - level).abs() < 0.02, "judge's bits: level {measured}");
    })
}

#[test]
fn pdm_output() -> TestResult {
    use programs::pdm;
    // pdm::out plays a PDM stream (one bit a step, here 16 clocks) of two
    // levels, 0.5 then -0.3, after a word of alternating bits. The test adds
    // the bit clock a PDM receiver would use (rising in mid-bit); the
    // community PDM decoder reads the bits at that clock.
    let program = pdm::out();
    let parts = [(0.5f64, 32 * 24usize), (-0.3, 32 * 24)];
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 15, pins: Pins { out_base: 8, ..Pins::default() } });
        let line = capture(&mut h, vec![output(0)]);
        let mut words = vec![0xAAAA_AAAAu32];
        for &(level, n) in &parts {
            let bits = pdm_bits(level, n);
            words.extend(bits.chunks(32).map(|c| c.iter().fold(0u32, |w, &b| w << 1 | u32::from(b))));
        }
        h.enable(1);
        feed(&mut h, 0, &words, |_| {});
        h.ticks(32 * 32 * 4);
        let samples = line.borrow();
        let first = samples.iter().position(|&s| s & 1 == 1).expect("output starts");
        let with_clock: Vec<u8> = samples[first..]
            .iter()
            .enumerate()
            .map(|(i, &s)| s | u8::from(i % 16 >= 8) << 1)
            .collect();
        // Every bit, played without a gap: the judge's bits, read at the
        // clock, are the words' bits.
        let seen: String = judge("pdm_out_bits", &with_clock, 1_875_000, "pdm:clk=1:dat=0", "pdm=right_bit").concat();
        let sent: String = words.iter().flat_map(|&w| (0..32).rev().map(move |i| if w >> i & 1 == 1 { '1' } else { '0' })).collect();
        let at = seen.find(&sent[..sent.len() - 32]).expect("the judge reads every bit played, without a gap");
        for (k, &(level, n)) in parts.iter().enumerate() {
            let from = at + 32 + k * n;
            // (the last word may still be playing)
            let measured = pdm_level(&seen[from..from + n - 32]);
            assert!((measured - level).abs() < 0.02, "level {level}: judge's bits {measured}");
        }
    })
}

#[test]
fn qspi_flash_read() -> TestResult {
    use programs::qspi;
    // The flash model of tests/protocols/buses.rs: command and address on
    // IO0 as SCK rises, 8 dummy clocks, then nibbles put out as SCK falls.
    // IO0 to IO3 on GPIO 0 to 3, SCK GPIO 8, CS GPIO 9. DSView's QSPI
    // decoder reads the pads: command, address, dummy clocks and the bytes,
    // which must be the words the program returned. `twolinesmode=qspi`:
    // otherwise it falls back to single-line SPI for a byte time whose IO2
    // or IO3 bits are all 0 or all 1, which flash data can be.
    let program = qspi::read();
    let memory: Vec<u8> = (0..1024u32).map(|i| (i * 7 + 3) as u8).collect();
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        let (mut sck, mut rises, mut cmd, mut out) = (false, 0usize, 0u32, 0xFu8);
        let mem = memory.clone();
        h.external = Some(Box::new(move |chip, _| {
            let (s, cs) = (out_pin(chip, 0), out_pin(chip, 1));
            if cs {
                rises = 0;
                cmd = 0;
                out = 0xF;
            } else if s && !sck {
                if rises < 32 {
                    let io0 = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 1;
                    cmd = cmd << 1 | u32::from(io0);
                }
                rises += 1;
            } else if !s && sck && rises >= 40 && cmd >> 24 == 0x6B {
                let n = rises - 40;
                let byte = mem[((cmd & 0xFF_FFFF) as usize + n / 2) % mem.len()];
                out = if n % 2 == 0 { byte >> 4 } else { byte & 15 };
            }
            sck = s;
            chip.uio_in = (chip.uio_in & !15) | out;
        }));
        let bus = capture(&mut h, vec![output(0), pad(0), pad(1), pad(2), pad(3), output(1)]);
        h.enable(1);
        let mut words = Vec::new();
        for (address, count) in [(0x100u32, 3u32), (0x3FE, 1)] {
            h.write(reg::txf(0), qspi::read_command(address));
            h.write(reg::txf(0), count - 1);
            h.ticks(4 * (40 + 8 * count as usize * 3) + 100);
            for _ in 0..count {
                words.push(h.read(reg::rxf(0)));
            }
        }
        let got = judge(
            "qspi_read",
            &bus.borrow(),
            30_000_000,
            "dsl_qspi:clk=0:io0=1:io1=2:io2=3:io3=4:cs=5:frame=yes:twolinesmode=qspi",
            "dsl_qspi=data-transfer",
        );
        let mut expected = Vec::new();
        let mut next = words.iter();
        for (address, count) in [(0x100u32, 3usize), (0x3FE, 1)] {
            expected.push("Command : Quad Output Fast Read".to_string());
            expected.push(format!("24-Bit Address : {address:#x}"));
            expected.push("Dummy Cycles".to_string());
            for w in next.by_ref().take(count) {
                expected.extend(w.to_be_bytes().iter().map(|b| format!("Read Data : {b:#04x}")));
            }
        }
        assert_eq!(got, expected);
        assert_eq!(words[0], 0x030A_1118, "flash bytes at 0x100");
    })
}

/// Level of open-drain line `n` (GPIO 0 to 7) as the device models leave
/// it on `uio_in`.
fn line(n: u8) -> Probe {
    Box::new(move |chip| chip.uio_in >> n & 1 == 1)
}

#[test]
fn ps2_host_to_device() -> TestResult {
    use programs::ps2;
    // The keyboard model of tests/protocols/pulse_coded.rs: DATA GPIO 0,
    // CLK GPIO 1, open drain, steps of 4 clocks, a keyboard clock of 160
    // clocks, except that the keyboard here starts clocking half a clock
    // period after the host releases CLK (the model there starts at once,
    // so CLK never shows the release). DSView's PS/2 decoder, which reads
    // both directions, reads the host's request to send (CLK released with
    // DATA low), the bytes on the rising edges of CLK, their parity, the
    // stop bit and the ACK.
    let program = ps2::host_tx();
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 0, out_base: 0, in_base: 0, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 3, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let (mut clk_low_since, mut requested, mut started) = (None::<u64>, false, None::<u64>);
        h.external = Some(Box::new(move |chip, cycle| {
            let driven = |n: u8| chip.uio_oe >> n & 1 == 1 && chip.uio_out >> n & 1 == 0;
            let (host_data, host_clk) = (driven(0), driven(1));
            if host_clk {
                clk_low_since.get_or_insert(cycle);
            } else if let Some(t) = clk_low_since.take() {
                requested = cycle - t >= 100;
            }
            if requested && !host_clk && host_data && started.is_none() {
                started = Some(cycle + 80);
            }
            let (mut dev_clk_low, mut dev_data_low) = (false, false);
            if let Some(s) = started.filter(|&s| cycle >= s) {
                let t = cycle - s;
                let n = (t / 160) as usize;
                if n < 11 {
                    dev_clk_low = t % 160 < 80;
                    dev_data_low = n == 10;
                } else {
                    started = None;
                    requested = false;
                }
            }
            let data = !(host_data || dev_data_low);
            let clk = !(host_clk || dev_clk_low);
            chip.uio_in = (chip.uio_in & !3) | u8::from(data) | u8::from(clk) << 1;
        }));
        let bus = capture(&mut h, vec![line(1), line(0)]);
        h.enable(1);
        for b in [0xEDu8, 0x02, 0xF4] {
            h.write(reg::txf(0), ps2::command(b));
            h.ticks(160 * 4 + 12 * 160 + 400);
        }
        let acks = [h.read(reg::rxf(0)), h.read(reg::rxf(0)), h.read(reg::rxf(0))];
        assert_eq!(acks, [0, 0, 0], "acknowledged");
        let got = judge(
            "ps2_host_tx",
            &bus.borrow(),
            1_000_000,
            "dsl_ps2:clk=0:data=1",
            "dsl_ps2=HSTART:DSTART:stop-bit:parity-ok:parity-err:word:ACK",
        );
        let expected: Vec<String> = [0xEDu8, 0x02, 0xF4]
            .iter()
            .flat_map(|b| ["Host Start".to_string(), format!("Data: {b:02x}"), "Parity OK".into(), "Stop bit".into(), "ACK".into()])
            .collect();
        assert_eq!(got, expected);
    })
}
