//! Independent checks: the lines that the protocol programs drive on the
//! whole chip, decoded by sigrok's protocol decoders (libsigrokdecode,
//! through `sigrok-cli`, in `nix develop .#sim`), which share no code with
//! ferisc's own encoders, decoders and device models.
//!
//! Each test records up to 8 pads once per system clock into a raw logic
//! capture (`target/tmp/sigrok/<test>.bin`, one byte per sample) and
//! declares a sample rate that turns the test's step rate back into the
//! protocol's real one, so the decoders also check the real timing.

use ferisc::config::Pins;
use ferisc::{instr, programs};
use ferisc_test::Chip;
use ferisc_test::harness::{Harness, SmSetup, reg};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;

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
    chip.ui_in = if level { chip.ui_in | bit } else { chip.ui_in & !bit };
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

/// Reads every word of RX FIFO `sm` into `into`.
fn drain(h: &mut Harness<'_>, sm: u8, into: &mut Vec<u32>) {
    while h.read(reg::FSTAT) >> (8 + sm) & 1 == 0 {
        into.push(h.read(reg::rxf(sm)));
    }
}

/// Loops output GPIO 8 back to input GPIO 8.
fn loopback(h: &mut Harness<'_>) {
    h.external = Some(Box::new(|chip, _| {
        let level = out_pin(chip, 0);
        drive(chip, 0, level);
    }));
}

type Probe = Box<dyn Fn(&Chip<'_>) -> bool>;

/// Output GPIO `8 + n`.
fn output(n: u8) -> Probe {
    Box::new(move |chip| out_pin(chip, n))
}

/// Input GPIO `8 + n`, as the chip sees it.
fn input(n: u8) -> Probe {
    Box::new(move |chip| chip.ui_in >> (3 + n) & 1 == 1)
}

/// Records `probes` (sigrok channels 0 up) after every rising edge.
fn capture(h: &mut Harness<'_>, probes: Vec<Probe>) -> Rc<RefCell<Vec<u8>>> {
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        let byte = probes.iter().enumerate().fold(0u8, |b, (i, p)| b | u8::from(p(chip)) << i);
        sink.borrow_mut().push(byte);
    }));
    samples
}

/// Runs `sigrok-cli` on a capture with the decoder stack `decoders` and
/// returns the text of the annotations `annotations` selects, in order.
fn sigrok(name: &str, samples: &[u8], samplerate: u64, decoders: &str, annotations: &str) -> Vec<String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sigrok");
    std::fs::create_dir_all(&dir).expect("capture directory");
    let file = dir.join(format!("{name}.bin"));
    std::fs::write(&file, samples).expect("capture file");
    let input = format!("binary:numchannels=8:samplerate={samplerate}");
    let out = Command::new("sigrok-cli")
        .args(["-I", &input, "-i"])
        .arg(&file)
        .args(["-P", decoders, "-A", annotations])
        .output()
        .expect("sigrok-cli: run the tests in `nix develop .#sim`");
    assert!(out.status.success(), "sigrok-cli: {}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).expect("UTF-8 annotations");
    if std::env::var_os("SIGROK_SHOW").is_some() {
        println!("{name}:\n{text}");
    }
    text.lines().map(|l| l.split_once(": ").map_or(l, |x| x.1).to_string()).collect()
}

fn hex(bytes: &[u8]) -> Vec<String> {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

#[test]
fn uart() -> TestResult {
    use programs::uart;
    let text = b"ferisc, decoded by sigrok";
    let (tx, rx) = (uart::tx(8), uart::rx(8, 4));
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        // 2 clocks a step, 8 steps a bit: 115,200 baud is 1,843,200 samples/s.
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        loopback(&mut h);
        let line = capture(&mut h, vec![output(0)]);
        h.enable(0b11);
        let words: Vec<u32> = text.iter().map(|&b| u32::from(b)).collect();
        feed(&mut h, 0, &words, |_| {});
        h.ticks(9 * 160 + 400);
        let got = sigrok("uart", &line.borrow(), 1_843_200, "uart:rx=0:baudrate=115200", "uart=rx-data");
        assert_eq!(got, hex(text));
    })
}

#[test]
fn spi_all_modes() -> TestResult {
    use programs::spi;
    let words = [0xA5C3u32, 0x0F0F, 0x8001, 0x1234];
    for mode in 0..4u8 {
        let program = spi::master_mode(mode, 3, 2, 16);
        with_chip(|mut h| {
            h.load(&program);
            let pins = Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() };
            h.configure(0, &program, SmSetup { clkdiv: 1, pins });
            // MISO is MOSI looped back.
            loopback(&mut h);
            h.enable(1);
            h.ticks(20);
            let lines = capture(&mut h, vec![output(0), output(1), input(0)]);
            for &w in &words {
                h.write(reg::txf(0), w << 16);
            }
            h.ticks(4 * 16 * 10 + 200);
            let decoder = format!("spi:mosi=0:clk=1:miso=2:cpol={}:cpha={}:wordsize=16", mode >> 1, mode & 1);
            let expected: Vec<String> = words.iter().map(|w| format!("{w:X}")).collect();
            let name = format!("spi_mode{mode}");
            assert_eq!(sigrok(&name, &lines.borrow(), 1_000_000, &decoder, "spi=mosi-data"), expected, "mode {mode}");
            assert_eq!(sigrok(&name, &lines.borrow(), 1_000_000, &decoder, "spi=miso-data"), expected, "mode {mode}");
        })?;
    }
    Ok(())
}

#[test]
fn i2s() -> TestResult {
    use programs::i2s;
    let frames: [(u16, u16); 4] = [(0x8001, 0x7FFE), (0x1234, 0xFEDC), (0, 0xFFFF), (0x5555, 0xAAAA)];
    let program = i2s::tx(16);
    with_chip(|mut h| {
        h.load(&program);
        // BCLK on GPIO 8, LRCLK 9, data 10; BCLK = clk / 4: 48 kHz is a
        // sample rate of 6.144 MHz.
        let pins = Pins { side_base: 8, out_base: 10, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        let lines = capture(&mut h, vec![output(0), output(1), output(2)]);
        for &(l, r) in &frames {
            h.write(reg::txf(0), u32::from(l) << 16 | u32::from(r));
        }
        h.enable(1);
        h.ticks(6 * 128 + 100);
        let got = sigrok("i2s", &lines.borrow(), 6_144_000, "i2s:sck=0:ws=1:sd=2", "i2s=left:right");
        let expected: Vec<String> = frames
            .iter()
            .flat_map(|&(l, r)| [format!("Left channel: {l:08x}"), format!("Right channel: {r:08x}")])
            .collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn ws2812_and_sk6812() -> TestResult {
    use programs::ws2812;
    let colours = [(0xFF, 0x00, 0x80), (0x12, 0x34, 0x56), (0x00, 0x00, 0x01)];
    for rgbw in [false, true] {
        let program = if rgbw { ws2812::tx_rgbw(3, 4, 3) } else { ws2812::tx(3, 4, 3) };
        with_chip(|mut h| {
            h.load(&program);
            // 8 clocks a step, 80 a bit: 1.25 us at 64 MHz.
            h.configure(0, &program, SmSetup { clkdiv: 7, pins: Pins { side_base: 8, ..Pins::default() } });
            let line = capture(&mut h, vec![output(0)]);
            for (i, &(r, g, b)) in colours.iter().enumerate() {
                h.write(reg::txf(0), if rgbw { ws2812::rgbw(r, g, b, i as u8 + 1) } else { ws2812::rgb(r, g, b) });
            }
            h.enable(1);
            h.ticks(3 * 32 * 80 + 4000);
            let decoder = if rgbw { "rgb_led_ws281x:din=0:wireorder=RGBW:textorder=wire" } else { "rgb_led_ws281x:din=0" };
            let got = sigrok(if rgbw { "sk6812" } else { "ws2812" }, &line.borrow(), 64_000_000, decoder, "rgb_led_ws281x=rgb");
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
fn dmx512() -> TestResult {
    use programs::dmx512;
    let tx = dmx512::tx();
    let packets = [[0u32, 255, 128, 1, 0x42], [0, 1, 2, 3, 4]];
    with_chip(|mut h| {
        h.load(&tx);
        // 2 clocks a step instead of 1 us.
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        for p in packets {
            let words: Vec<u32> = std::iter::once(4).chain(p).collect();
            feed(&mut h, 0, &words, |_| {});
            h.ticks(2 * 1300);
        }
        // 2 MHz: 1 us steps, 250 kbaud 8N2 with the break and mark after it.
        let decoders = "uart:rx=0:baudrate=250000:stop_bits=2,dmx512:format=hex:show_zero=yes";
        let got = sigrok("dmx512", &line.borrow(), 2_000_000, decoders, "dmx512=startcode:chan_data:break:error");
        let expected: Vec<String> = packets
            .iter()
            .flat_map(|p| {
                let mut v = vec!["BREAK".to_string(), format!("STARTCODE {:02X}", p[0])];
                v.extend(p[1..].iter().enumerate().map(|(i, s)| format!("CHANNEL {}: {s:02X}", i + 1)));
                v
            })
            .collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn midi() -> TestResult {
    use programs::{midi, uart};
    let tx = uart::tx(8);
    let bytes = [midi::note_on(0, 60, 100).to_vec(), midi::control_change(9, 7, 127).to_vec(), midi::note_off(0, 60, 0).to_vec()].concat();
    with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        let words: Vec<u32> = bytes.iter().map(|&b| u32::from(b)).collect();
        feed(&mut h, 0, &words, |_| {});
        h.ticks(10 * 16 * 8 + 400);
        // 16 clocks a bit: 31,250 baud is 500,000 samples/s.
        let got = sigrok("midi", &line.borrow(), 500_000, "uart:rx=0:baudrate=31250,midi", "midi=text-verbose");
        assert_eq!(
            got,
            [
                "Channel 1: note on (note = 60 'C4', velocity = 100)",
                "Channel 10: control change 'channel volume MSB (formerly main volume)' (param = 0x7f)",
                "Channel 1: note off (note = 60 'C4', velocity = 0)",
            ]
        );
    })
}

#[test]
fn modbus_rtu() -> TestResult {
    use programs::{modbus, rs485};
    // The client on SM0 (GPIO 8, DE 9), the server on SM1 (GPIO 10, DE 11).
    let tx = rs485::tx(8, 9);
    let request = modbus::read_holding_registers(1, 0, 10);
    let response = modbus::frame(&[0x01, 0x03, 0x04, 0x02, 0x2B, 0x00, 0x64]);
    with_chip(|mut h| {
        h.load_into(0b11, &tx);
        for (sm, base) in [(0, 8), (1, 10)] {
            let pins = Pins { out_base: base, set_base: base, side_base: base + 1, ..Pins::default() };
            h.configure(sm, &tx, SmSetup { clkdiv: 1, pins });
            h.exec(sm, instr!(set(pins, 1)));
        }
        let lines = capture(&mut h, vec![output(0), output(2)]);
        h.enable(0b11);
        for (sm, f) in [(0, &request[..]), (1, &response)] {
            feed(&mut h, sm, &modbus::words(f), |_| {});
            h.ticks(16 * 11 * 10 + 1000);
        }
        // 16 clocks a bit: 19,200 baud 8E1 is 307,200 samples/s.
        let got = sigrok("modbus", &lines.borrow(), 307_200, "uart:tx=0:rx=1:baudrate=19200:parity=even,modbus", "modbus");
        assert_eq!(
            got,
            [
                "Slave ID: 1",
                "Function 3: Read Holding Registers",
                "Start at address 0x0 / 30001",
                "Read 10 units of data",
                "CRC correct",
                "Slave ID: 1",
                "Function 3: Read Holding Registers",
                "Byte count: 4",
                "0x022B / 555",
                "0x0064 / 100",
                "CRC correct",
            ]
        );
    })
}

#[test]
fn sbus() -> TestResult {
    use programs::sbus;
    let tx = sbus::tx();
    let mut channels = [1024u16; 16];
    channels[0] = 172;
    channels[1] = 1811;
    channels[15] = 0x555;
    let frame = sbus::encode(&channels, 0b0001);
    with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        let words: Vec<u32> = frame.iter().map(|&b| sbus::word(b)).collect();
        feed(&mut h, 0, &words, |_| {});
        h.ticks(20 * 12 * 8 + 400);
        // 20 clocks a bit: 100,000 baud 8E2 (inverted) is 2 Msamples/s.
        let got = sigrok(
            "sbus",
            &line.borrow(),
            2_000_000,
            "uart:rx=0:baudrate=100000:parity=even:stop_bits=2:invert_rx=yes,sbus_futaba",
            "sbus_futaba",
        );
        let mut expected = vec!["0x0f".to_string()];
        expected.extend(channels.iter().map(|c| c.to_string()));
        // Digital channels 17 and 18, frame lost, failsafe, footer.
        expected.extend(["1", "0", "0", "0", "0x00"].map(String::from));
        assert_eq!(got, expected);
    })
}

#[test]
fn spdif() -> TestResult {
    use programs::spdif;
    let program = spdif::tx();
    let frames: Vec<(i32, i32)> = (0..8).map(|i| (i * 0x1111 - 0x4000, -i * 0x0101)).collect();
    let words = spdif::encode(&frames, &spdif::consumer_status(48_000));
    with_chip(|mut h| {
        h.load(&program);
        // 4 clocks a half cell: 48 kHz (6.144 M half cells/s) is a sample
        // rate of 24.576 MHz.
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, ..Pins::default() } });
        let line = capture(&mut h, vec![output(0)]);
        feed(&mut h, 0, &words[..8], |_| {});
        h.enable(1);
        feed(&mut h, 0, &words[8..], |_| {});
        h.ticks(8 * 128 + 200);
        let got = sigrok("spdif", &line.borrow(), 24_576_000, "spdif:data=0", "spdif=samples");
        // The decoder locks on at the first right channel preamble.
        let expected: Vec<String> = frames
            .iter()
            .flat_map(|&(l, r)| [l, r])
            .skip(1)
            .map(|s| format!("Audio 0x{:x}", s & 0xFF_FFFF))
            .collect();
        // and gives the last sample at the next preamble.
        assert!(got.len() >= 14);
        assert_eq!(got, expected[..got.len()]);
    })
}

#[test]
fn usb_power_delivery() -> TestResult {
    use programs::{bmc, spdif, usb_pd};
    use usb_pd::Sop;
    let caps = [usb_pd::fixed_pdo(5000, 3000), usb_pd::fixed_pdo(9000, 3000)];
    let mut words = usb_pd::encode(Sop::Sop, usb_pd::header(usb_pd::SOURCE_CAPABILITIES, 2, 0, true, true), &caps);
    words.extend(usb_pd::encode(Sop::Sop, usb_pd::header(usb_pd::GOOD_CRC, 0, 0, false, false), &[]));
    words.extend(usb_pd::encode(Sop::Sop, usb_pd::header(usb_pd::REQUEST, 1, 1, false, false), &[usb_pd::request(2, 2000, 3000)]));
    words.extend(bmc::encode(&usb_pd::hard_reset_bits()));
    let program = spdif::tx();
    with_chip(|mut h| {
        h.load(&program);
        // 8 clocks a half cell: 300 kbit/s is 4.8 Msamples/s.
        h.configure(0, &program, SmSetup { clkdiv: 7, pins: Pins { out_base: 8, ..Pins::default() } });
        let line = capture(&mut h, vec![output(0)]);
        feed(&mut h, 0, &words[..8], |_| {});
        h.enable(1);
        feed(&mut h, 0, &words[8..], |_| {});
        // The decoder ends a packet after 1 ms of idle.
        h.ticks(8 * 256 + 6000);
        let got = sigrok("usb_pd", &line.borrow(), 4_800_000, "usb_power_delivery:cc1=0:fulltext=yes", "usb_power_delivery=text:warning");
        // Without the packet numbers and times.
        let got: Vec<&str> = got.iter().map(|t| t.split_once("): ").map_or(t.as_str(), |x| x.1)).collect();
        assert_eq!(
            got,
            [
                "(r3) SRC[0]: SOURCE CAP - [1] [Fixed] 5V 3A (15W) - [2] [Fixed] 9V 3A (27W)",
                "(r3) SNK[0]: GOOD CRC",
                "(r3) SNK[1]: REQUEST - [1] (PDO #2: Fixed 9V) 2A (operating) / 3A (max)",
                "HRST",
            ]
        );
    })
}

#[test]
fn wiegand() -> TestResult {
    use programs::wiegand;
    let tx = wiegand::tx(26, 5, 0);
    let frames = [wiegand::h10301(42, 12345), wiegand::h10301(1, 0xFFFF)];
    with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 3, pins: Pins { set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 3)));
        let lines = capture(&mut h, vec![output(0), output(1)]);
        h.enable(1);
        for f in frames {
            h.write(reg::txf(0), f << 6);
            h.ticks(26 * 136 + 2000);
        }
        // A bit every 136 clocks: 1 ms bits at 136,000 samples/s.
        let got = sigrok("wiegand", &lines.borrow(), 136_000, "wiegand:d0=0:d1=1:bitwidth_ms=1", "wiegand=bit");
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
        with_chip(|mut h| {
            h.load(&tx);
            h.configure(0, &tx, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, ..Pins::default() } });
            let mut last_high: Option<u64> = None;
            h.external = Some(Box::new(move |chip, cycle| {
                if out_pin(chip, 0) {
                    last_high = Some(cycle);
                }
                drive(chip, 1, last_high.is_none_or(|t| cycle - t > 16));
            }));
            let line = capture(&mut h, vec![input(1)]);
            h.ticks(2000);
            h.enable(1);
            feed(&mut h, 0, &words, |_| {});
            let periods: u32 = words.iter().map(|w| (w >> 1) + 1).sum();
            h.ticks(12 * periods as usize + 20_000);
            let got = sigrok(name, &line.borrow(), 456_000, decoder, fields);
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
fn lin() -> TestResult {
    use programs::lin;
    let tx = lin::tx(8);
    let data = [0x01u8, 0x80, 0xFF];
    with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        let words: Vec<u32> = lin::header(0x10).into_iter().chain(lin::response(0x10, &data)).collect();
        feed(&mut h, 0, &words, |_| {});
        h.ticks(8 * 16 * 10 + 400);
        // 16 clocks a bit: 19,200 baud is 307,200 samples/s.
        let got = sigrok("lin", &line.borrow(), 307_200, "uart:rx=0:baudrate=19200,lin", "lin");
        let check = lin::checksum(lin::pid(0x10), &data, true);
        assert_eq!(
            got,
            ["Break condition", "Sync", "ID: 10 Parity: 1 (ok)", "Data: 0x01", "Data: 0x80", "Data: 0xFF", &format!("Checksum: 0x{check:02X}")]
        );
    })
}

#[test]
fn i2c() -> TestResult {
    use programs::i2c;
    const ADDRESS: u8 = 0x42;
    // The target on SM1, with the monitor on SM3 that tells it of STARTs.
    let (controller, target, monitor) = (i2c::controller(4), i2c::target(ADDRESS, 0), i2c::monitor(0, 2));
    with_chip(|mut h| {
        // Open drain: SDA and SCL are low when any pin drives them
        // (controller on GPIO 0 and 1, target on 2 and 3).
        let sda = |chip: &Chip<'_>| chip.uio_oe & 0b0101 == 0;
        let scl = |chip: &Chip<'_>| chip.uio_oe & 0b1010 == 0;
        h.external = Some(Box::new(move |chip, _| {
            let lines = u8::from(sda(chip)) | u8::from(scl(chip)) << 1;
            chip.uio_in = lines | lines << 2;
        }));
        h.load_into(0b01, &controller);
        h.load_into(0b10, &target);
        let bus = |base: u8| Pins { set_base: base, out_base: base, in_base: base, jmp_pin: base, ..Pins::default() };
        // 5 clocks a step, 100 a bit: 100 kHz at 10 Msamples/s.
        h.configure(0, &controller, SmSetup { clkdiv: 4, pins: bus(0) });
        h.configure(1, &target, SmSetup { clkdiv: 0, pins: bus(2) });
        h.load_into(0b1000, &monitor);
        h.configure(3, &monitor, SmSetup { clkdiv: 0, pins: Pins { in_base: 2, jmp_pin: 3, ..Pins::default() } });
        for sm in 0..2 {
            h.exec(sm, instr!(set(pins, 0)));
            h.exec(sm, instr!(set(pindirs, 0)));
        }
        h.enable(0b1011);
        h.ticks(100);
        let lines = capture(&mut h, vec![Box::new(sda), Box::new(scl)]);
        for byte in [0x3C, 0xC3] {
            h.write(reg::txf(1), byte);
        }
        let w = ADDRESS << 1;
        let words = [
            i2c::write(true, w, false),
            i2c::write(false, 0x10, false),
            i2c::write(false, 0xA5, true),
            i2c::write(true, 0x23 << 1, true),
            i2c::write(true, w, false),
            i2c::write(false, 0x05, false),
            i2c::write(true, w | 1, false),
            i2c::read(false, false),
            i2c::read(true, true),
        ];
        // The controller pushes a word per byte: read them, or it stalls.
        let mut replies = Vec::new();
        for &word in &words {
            feed(&mut h, 0, &[word], |_| {});
            h.ticks(1500);
            replies.push(h.read(reg::rxf(0)));
        }
        h.ticks(500);
        // A read word's byte is above its acknowledge bit.
        assert_eq!(replies[7..].iter().map(|r| (r >> 1) as u8).collect::<Vec<_>>(), [0x3C, 0xC3]);
        let got = sigrok(
            "i2c",
            &lines.borrow(),
            10_000_000,
            "i2c:sda=0:scl=1",
            "i2c=start:repeat-start:stop:ack:nack:address-read:address-write:data-read:data-write",
        );
        let expected = [
            "Start", "Write", "Address write: 42", "ACK", "Data write: 10", "ACK", "Data write: A5", "ACK", "Stop",
            "Start", "Write", "Address write: 23", "NACK", "Stop",
            "Start", "Write", "Address write: 42", "ACK", "Data write: 05", "ACK",
            "Start repeat", "Read", "Address read: 42", "ACK", "Data read: 3C", "ACK", "Data read: C3", "NACK", "Stop",
        ];
        assert_eq!(got, expected);
    })
}

/// Bits of a classical CAN base data frame from start of frame to the end
/// of the data field.
fn can_frame(id: u16, data: &[u8]) -> Vec<bool> {
    let control = data.len() as u32; // RTR, IDE, r0 dominant, DLC
    let mut bits = vec![false];
    bits.extend((0..11).rev().map(|i| id >> i & 1 == 1));
    bits.extend((0..7).rev().map(|i| control >> i & 1 == 1));
    bits.extend(data.iter().flat_map(|&b| (0..8).rev().map(move |i| b >> i & 1 == 1)));
    bits
}

#[test]
fn can() -> TestResult {
    use programs::can;
    let (tx, rx) = (can::tx(), can::rx(1));
    let frames = [(0x123u16, vec![0xDEu8, 0xAD, 0xBE, 0xEF, 0x00, 0x00, 0xFF, 0xFF]), (0x7EF, vec![]), (0x000, vec![0x00, 0x1F])];
    with_chip(|mut h| {
        // The bus is the wired AND of the transmitter (GPIO 8) and the
        // receiver's acknowledge (GPIO 9), read on input GPIO 8.
        let bus = |chip: &Chip<'_>| chip.uo_out & 0b11 == 0b11;
        h.external = Some(Box::new(move |chip, _| {
            let level = bus(chip);
            drive(chip, 0, level);
        }));
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        // 5 clocks a step, 10 steps a bit: 1 Mbit/s at 50 Msamples/s.
        h.configure(0, &tx, SmSetup { clkdiv: 4, pins: Pins { out_base: 8, set_base: 8, in_base: 8, ..Pins::default() } });
        h.configure(1, &rx, SmSetup { clkdiv: 4, pins: Pins { out_base: 9, set_base: 9, in_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        h.exec(1, instr!(set(pins, 1)));
        h.ticks(20);
        h.enable(0b11);
        let line = capture(&mut h, vec![Box::new(bus)]);
        for (id, data) in &frames {
            let bits = can_frame(*id, data);
            h.write(reg::txf(0), bits.len() as u32 - 1);
            for chunk in bits.chunks(32) {
                h.write(reg::txf(0), chunk.iter().enumerate().fold(0, |w, (i, &b)| w | u32::from(b) << (31 - i)));
            }
            h.ticks(50 * (bits.len() * 5 / 4 + 45));
            while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                h.read(reg::rxf(1));
            }
            while h.read(reg::FSTAT) >> 8 & 1 == 0 {
                h.read(reg::rxf(0));
            }
        }
        let got = sigrok("can", &line.borrow(), 50_000_000, "can:can_rx=0", "can=id:dlc:data:ack-slot:warning");
        let expected: Vec<String> = frames
            .iter()
            .flat_map(|(id, data)| {
                let mut v = vec![format!("Identifier: {id} (0x{id:x})"), format!("Data length code: {}", data.len())];
                v.extend(data.iter().enumerate().map(|(i, b)| format!("Data byte {i}: 0x{b:02x}")));
                v.push("ACK slot: ACK".into());
                v
            })
            .collect();
        // No warning: stuffing, CRC-15 and the fixed-form bits are right.
        assert_eq!(got, expected);
    })
}

/// Whether sigrok's CAN decoder finds the end of a CAN FD frame: it also
/// destuffs the stuff count and CRC field as if their stuff bits were
/// dynamic, so it miscounts when five equal bits come before a fixed stuff
/// bit there. (It also gives 16-byte frames a CRC-21; the test has none.)
fn sigrok_reads_can_fd(bits: &[bool], len: usize) -> bool {
    let width = if len > 16 { 21 } else { 17 };
    let tail = 4 + width + (4 + width as usize).div_ceil(4);
    (bits.len() - tail..bits.len()).all(|p| !(bits[p - 5..p].iter().all(|&b| b == bits[p - 5]) && bits[p] != bits[p - 5]))
}

#[test]
fn can_fd() -> TestResult {
    use programs::can_fd;
    // Frames of 7, 12, 20 and 64 bytes whose CRC field the decoder reads
    // (the first that does for each length).
    let frames: Vec<(u16, Vec<u8>)> = [(0x123u16, 7usize), (0x7EF, 12), (0x055, 20), (0x400, 64)]
        .into_iter()
        .map(|(id, len)| {
            (0u8..=255)
                .map(|k| (id, (0..len).map(|i| (i as u8).wrapping_mul(37).wrapping_add(k)).collect::<Vec<u8>>()))
                .find(|(id, data)| sigrok_reads_can_fd(&can_fd::frame(*id, data, false), len))
                .expect("a frame the decoder reads")
        })
        .collect();
    let (tx, rx) = (can_fd::tx(20), can_fd::rx(20, 0));
    let (c17, c21) = (can_fd::checker(20, false, 0), can_fd::checker(20, true, 0));
    with_chip(|mut h| {
        // Transmitter GPIO 8, the checkers' acknowledge GPIO 9 and 10; the
        // bus is their wired AND, read on input GPIO 8.
        let bus = |chip: &Chip<'_>| chip.uo_out & 0b111 == 0b111;
        h.external = Some(Box::new(move |chip, _| {
            let level = bus(chip);
            drive(chip, 0, level);
        }));
        for (sm, program) in [&tx, &rx, &c17, &c21].into_iter().enumerate() {
            h.load_into(1 << sm, program);
            let out = [8, 11, 9, 10][sm];
            let pins = Pins { out_base: out, set_base: out, in_base: 8, jmp_pin: 8, ..Pins::default() };
            // 3 clocks a step, 20 steps a bit: 1 Mbit/s at 60 Msamples/s.
            h.configure(sm as u8, program, SmSetup { clkdiv: 2, pins });
        }
        for sm in [0, 2, 3] {
            h.exec(sm, instr!(set(pins, 1)));
        }
        h.exec(1, can_fd::rx_start(&rx));
        h.ticks(20);
        h.enable(0b1111);
        let line = capture(&mut h, vec![Box::new(bus)]);
        h.ticks(12 * 60);
        // The receiver returns up to 18 words a frame: drain the FIFOs as
        // it goes.
        let mut acks = Vec::new();
        let mut drain = |h: &mut Harness<'_>| {
            let empty = h.read(reg::FSTAT) >> 8;
            for sm in 0..4 {
                if empty >> sm & 1 == 0 {
                    let word = h.read(reg::rxf(sm));
                    if sm == 0 {
                        acks.push(word);
                    }
                }
            }
        };
        for (id, data) in &frames {
            for word in can_fd::words(&can_fd::frame(*id, data, false)) {
                while h.read(reg::FSTAT) >> 16 & 1 == 1 {
                    drain(&mut h);
                    h.ticks(200);
                }
                h.write(reg::txf(0), word);
            }
            // The FIFO still holds up to 8 words.
            for _ in 0..50 {
                h.ticks(500);
                drain(&mut h);
            }
        }
        assert_eq!(acks, [0; 4], "every frame acknowledged");
        let got = sigrok(
            "can_fd",
            &line.borrow(),
            60_000_000,
            "can:can_rx=0:nominal_bitrate=1000000:fast_bitrate=1000000",
            "can=id:dlc:data:ack-slot:warning",
        );
        let expected: Vec<String> = frames
            .iter()
            .flat_map(|(id, data)| {
                let mut v = vec![format!("Identifier: {id} (0x{id:x})"), format!("Data length code: {}", can_fd::dlc(data.len()))];
                v.extend(data.iter().enumerate().map(|(i, b)| format!("Data byte {i}: 0x{b:02x}")));
                v.push("ACK slot: ACK".into());
                v
            })
            .collect();
        assert_eq!(got, expected);
    })
}

/// CRC-8 of 1-Wire ROM codes (polynomial 0x31 reflected).
fn crc8_maxim(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |mut crc, &b| {
        crc ^= b;
        for _ in 0..8 {
            crc = if crc & 1 == 1 { crc >> 1 ^ 0x8C } else { crc >> 1 };
        }
        crc
    })
}

#[test]
fn onewire() -> TestResult {
    use programs::onewire;
    // 2 clocks a step instead of 1 us: 2 Msamples/s.
    const US: u64 = 2;
    let mut rom = vec![0x28, 0xFF, 0x4C, 0x8A, 0x10, 0x16, 0x03];
    rom.push(crc8_maxim(&rom));
    let rom_bits: Vec<bool> = rom.iter().flat_map(|&b| (0..8).map(move |i| b >> i & 1 == 1)).collect();
    let program = onewire::controller();
    with_chip(|mut h| {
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
        h.external = Some(Box::new(move |chip, cycle| {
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
        }));
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { set_base: 4, out_base: 4, in_base: 4, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let line = capture(&mut h, vec![Box::new(|chip: &Chip<'_>| chip.uio_in >> 4 & 1 == 1)]);
        h.enable(1);
        let mut words = vec![onewire::reset(), onewire::byte(0x33)];
        words.extend([onewire::byte(0xFF); 8]);
        let mut replies = Vec::new();
        for w in words {
            h.write(reg::txf(0), w);
            while h.read(reg::FSTAT) >> 8 & 1 == 1 {
                h.ticks(100);
            }
            replies.push(h.read(reg::rxf(0)));
        }
        h.ticks(200);
        let got = sigrok("onewire", &line.borrow(), 2_000_000, "onewire_link:owr=0,onewire_network", "onewire_network");
        let code = rom.iter().rev().fold(0u64, |v, &b| v << 8 | u64::from(b));
        assert_eq!(got, ["Reset/presence: true".to_string(), "ROM command: 0x33 'Read ROM'".into(), format!("ROM: 0x{code:016x}")]);
        let read: Vec<u8> = replies[2..].iter().map(|&w| w as u8).collect();
        assert_eq!(read, rom);
    })
}

/// A clause 22 PHY at address `addr` with 32 registers, on MDIO (GPIO 0,
/// pull-up, open drain) and MDC (GPIO 8); `seen` gets every frame.
fn mdio_phy(addr: u8, regs: Rc<RefCell<[u16; 32]>>, seen: Rc<RefCell<Vec<(u8, u8, u8, u16)>>>) -> impl FnMut(&mut Chip<'_>, u64) {
    let (mut mdc, mut ones, mut bits) = (false, 0usize, None::<Vec<bool>>);
    let mut drive_out: Option<bool> = None;
    let mut answer: Vec<bool> = Vec::new();
    move |chip, _| {
        let controller_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
        let line = !controller_low && drive_out != Some(false);
        let clk = out_pin(chip, 0);
        if clk && !mdc {
            match bits.as_mut() {
                None => {
                    if line {
                        ones += 1;
                    } else if ones >= 32 {
                        bits = Some(vec![false]);
                    } else {
                        ones = 0;
                    }
                }
                Some(b) => {
                    b.push(line);
                    let field = |b: &[bool], from: usize, n: usize| b[from..from + n].iter().fold(0u32, |v, &x| v << 1 | u32::from(x));
                    let n = b.len();
                    if n == 14 {
                        let (op, phy, reg) = (field(b, 2, 2), field(b, 4, 5), field(b, 9, 5));
                        if op == 0b10 && phy == u32::from(addr) {
                            let value = regs.borrow()[reg as usize];
                            // Turnaround: released, then 0; then the data.
                            answer = std::iter::once(false).chain((0..16).rev().map(|i| value >> i & 1 == 1)).collect();
                            answer.reverse();
                        }
                    }
                    if n >= 15 {
                        drive_out = answer.pop();
                    }
                    if n == 32 {
                        let (op, phy, reg, data) = (field(b, 2, 2), field(b, 4, 5), field(b, 9, 5), field(b, 16, 16));
                        if op == 0b01 && phy == u32::from(addr) {
                            regs.borrow_mut()[reg as usize] = data as u16;
                        }
                        seen.borrow_mut().push((op as u8, phy as u8, reg as u8, data as u16));
                        bits = None;
                        ones = 0;
                        drive_out = None;
                    }
                }
            }
        }
        mdc = clk;
        let line = !controller_low && drive_out != Some(false);
        chip.uio_in = (chip.uio_in & !1) | u8::from(line);
    }
}


#[test]
fn mdio() -> TestResult {
    use programs::mdio;
    let program = mdio::controller(3);
    let regs = Rc::new(RefCell::new([0u16; 32]));
    regs.borrow_mut()[2] = 0x0022;
    regs.borrow_mut()[3] = 0x1622;
    let seen = Rc::new(RefCell::new(Vec::new()));
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() };
        // 12 clocks an MDC period: 2.5 MHz at 30 Msamples/s.
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.external = Some(Box::new(mdio_phy(1, regs.clone(), seen.clone())));
        let lines = capture(&mut h, vec![output(0), Box::new(|chip: &Chip<'_>| chip.uio_in & 1 == 1)]);
        h.enable(1);
        let frames = [mdio::read(1, 2), mdio::read(1, 3), mdio::write(1, 4, 0x01E1), mdio::read(1, 4)];
        for &w in &frames {
            h.write(reg::txf(0), w);
        }
        h.ticks(frames.len() * 64 * 12 + 200);
        let got = sigrok("mdio", &lines.borrow(), 30_000_000, "mdio:mdc=0:mdio=1", "mdio=decode:frame-error");
        assert_eq!(
            got,
            [
                "READ:  0022 PHYAD: 01 REGAD: 02",
                "READ:  1622 PHYAD: 01 REGAD: 03",
                "WRITE: 01E1 PHYAD: 01 REGAD: 04",
                "READ:  01E1 PHYAD: 01 REGAD: 04",
            ]
        );
    })
}

#[test]
fn dali() -> TestResult {
    use programs::dali;
    let forward = [dali::forward(dali::short_address(5, true), 254), dali::forward(dali::group_address(3, false), 0x05), dali::forward(dali::broadcast(false), 0x00)];
    let tx = dali::tx(8, 16);
    with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        for &w in &forward {
            h.write(reg::txf(0), w);
        }
        h.ticks(3 * 2 * 16 * 19 + 400);
        // Half bits of 16 clocks: 1,200 bit/s at 38,400 samples/s.
        let got = sigrok("dali", &line.borrow(), 38_400, "dali:dali=0", "dali=address:command:raw");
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
fn tdm() -> TestResult {
    use programs::tdm;
    // 4 slots of 16 bits: BCLK GPIO 8, FSYNC GPIO 9, data GPIO 10.
    let program = tdm::tx(4, 16);
    let slots: Vec<u16> = (0..16u16).map(|i| 0x1111u16.wrapping_mul(i) ^ 0x8001).collect();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, out_base: 10, ..Pins::default() } });
        let lines = capture(&mut h, vec![output(0), output(1), output(2)]);
        h.enable(1);
        // The decoder expects DSP mode A (data one bit after the frame sync):
        // the host starts the data one bit late, then a frame of padding.
        let mut bits = vec![false];
        bits.extend(slots.iter().flat_map(|&s| (0..16).rev().map(move |i| s >> i & 1 == 1)));
        bits.resize(20 * 16, false);
        let words: Vec<u32> = bits.chunks(16).map(|c| c.iter().fold(0u32, |w, &b| w << 1 | u32::from(b)) << 16).collect();
        feed(&mut h, 0, &words, |_| {});
        h.ticks(6 * 64 * 2);
        // BCLK = clk / 2: 48 kHz frames of 4 x 16 bits at 6.144 Msamples/s.
        let got = sigrok("tdm", &lines.borrow(), 6_144_000, "tdm_audio:clock=0:frame=1:data=2:bps=16:channels=4", "tdm_audio");
        let expected: Vec<String> = slots.iter().enumerate().map(|(i, s)| format!("Channel {}: {s:04x}", i % 4 + 1)).collect();
        assert_eq!(got[..16], expected);
    })
}

#[test]
fn cec() -> TestResult {
    use programs::cec;
    // The CEC line on GPIO 0 (open drain), steps of 4 clocks instead of
    // 50 us; a TV at logical address 0 acknowledges its blocks.
    const STEP: u64 = 4;
    let program = cec::initiator();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { set_base: 0, out_base: 0, in_base: 0, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let (mut line, mut fell, mut bit) = (true, None::<u64>, 0usize);
        let (mut byte, mut eom, mut ours, mut started) = (0u8, false, false, false);
        let mut message: Vec<u8> = Vec::new();
        let mut ack_until = 0u64;
        h.external = Some(Box::new(move |chip, cycle| {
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
        }));
        let line = capture(&mut h, vec![Box::new(|chip: &Chip<'_>| chip.uio_in & 1 == 1)]);
        h.enable(1);
        // Image View On from a player (4) to the TV (0), then a poll of
        // address 5, which nobody acknowledges.
        let mut words = cec::message(4, 0, &[0x04]);
        words.extend(cec::message(4, 5, &[]));
        for &w in &words {
            h.write(reg::txf(0), w);
        }
        h.ticks((STEP as usize) * (2 * 90 + 3 * 52 * 10) + 2000);
        // 50 us steps of 4 clocks: 80,000 samples/s.
        let got = sigrok("cec", &line.borrow(), 80_000, "cec:cec=0", "cec=st:byte:eom-0:eom-1:ack:nack:warning:frame");
        assert_eq!(got, ["ST", "0x40", "EOM=N", "ACK", "0x04", "EOM=Y", "ACK", "40:04", "ST", "0x45", "EOM=Y", "NACK", "45"]);
    })
}

#[test]
fn jtag() -> TestResult {
    use programs::jtag;
    // TDI GPIO 8, TMS 9, TCK 10; TDO (input GPIO 8) is TDI looped back.
    let program = jtag::probe(2, 2);
    let mut pairs = vec![(true, false); 5]; // Test-Logic-Reset
    pairs.extend([(false, false), (true, false), (true, false), (false, false), (false, false)]); // to Shift-IR
    let ir = 0b1110u32;
    pairs.extend((0..4).map(|i| (i == 3, ir >> i & 1 == 1)));
    pairs.extend([(true, false), (false, false), (true, false), (false, false), (false, false)]); // Update-IR, Idle, to Shift-DR
    let dr = 0xDEAD_BEEFu32;
    pairs.extend((0..32).map(|i| (i == 31, dr >> i & 1 == 1)));
    pairs.extend([(true, false), (false, false), (false, false)]); // Update-DR, Idle
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, side_base: 10, in_base: 8, ..Pins::default() } });
        loopback(&mut h);
        let lines = capture(&mut h, vec![output(0), output(1), output(2), input(0)]);
        h.enable(1);
        feed(&mut h, 0, &jtag::pack(&pairs), |_| {});
        h.ticks(pairs.len() * 8 + 200);
        let got = sigrok(
            "jtag",
            &lines.borrow(),
            8_000_000,
            "jtag:tdi=0:tms=1:tck=2:tdo=3",
            "jtag=bitstring-tdi:bitstring-tdo:update-ir:update-dr",
        );
        let dr_bits = format!("{dr:032b} (0x{dr:x}), 32 bits");
        assert_eq!(
            got,
            [
                "IR TDI: 1110 (0xe), 4 bits".to_string(),
                "IR TDO: 1110 (0xe), 4 bits".into(),
                "UPDATE-IR".into(),
                format!("DR TDI: {dr_bits}"),
                format!("DR TDO: {dr_bits}"),
                "UPDATE-DR".into(),
            ]
        );
    })
}

#[test]
fn usb_full_speed() -> TestResult {
    use programs::usb;
    // The same programs as at low speed, with D+ first (GPIO 8, the line
    // that is high at J) and D- on GPIO 9. 1 clock a step, 5 steps a bit:
    // 12 Mbit/s at 60 Msamples/s.
    let (link, rx) = (usb::half_duplex(5, 1, 5), usb::rx(5, 5));
    let payload = [0x12u8, 0x01, 0x00, 0x02, 0x00, 0x00, 0x00, 0x40];
    let packets: Vec<Vec<u8>> = vec![
        vec![0x69, 0x01, 0xE8], // IN to address 1, endpoint 0
        [&[0x4B][..], &payload, &usb::crc16(&payload)].concat(),
        vec![0xD2], // ACK
    ];
    with_chip(|mut h| {
        h.load_into(0b01, &link);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, ..Pins::default() };
        h.configure(0, &link, SmSetup { clkdiv: 0, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 0, pins });
        h.exec(0, instr!(set(pins, 1))); // idle J
        h.external = Some(Box::new(|chip, _| chip.ui_in = (chip.ui_in & !0b1_1000) | (chip.uo_out & 0b11) << 3));
        let lines = capture(&mut h, vec![output(0), output(1)]);
        h.ticks(10);
        h.enable(0b11);
        // A word lasts 160 clocks on the line: the host sends each packet
        // in one quad burst (at most 8 words, the FIFO).
        h.set_quad(true);
        let mut sink = Vec::new();
        for p in &packets {
            h.write_burst(reg::txf(0), &usb::frame(p));
            for _ in 0..4 {
                h.ticks(200);
                drain(&mut h, 1, &mut sink);
                drain(&mut h, 0, &mut sink);
            }
        }
        let got = sigrok(
            "usb_full_speed",
            &lines.borrow(),
            60_000_000,
            "usb_signalling:dp=0:dm=1:signalling=full-speed,usb_packet:signalling=full-speed",
            "usb_packet",
        );
        let crc = |p: &[u8]| u16::from_le_bytes([p[p.len() - 2], p[p.len() - 1]]);
        let mut expected: Vec<String> =
            ["SYNC: 00000001", "PID: IN", "Address: 1", "Endpoint: 0"].map(String::from).to_vec();
        expected.extend(["CRC5: 0x1D", "IN ADDR 1 EP 0", "SYNC: 00000001", "PID: DATA1"].map(String::from));
        expected.extend(payload.iter().map(|b| format!("Databyte: {b:02X}")));
        expected.push(format!("CRC16: 0x{:04X}", crc(&packets[1])));
        expected.extend(["DATA1 [ 12 01 00 02 00 00 00 40 ]", "SYNC: 00000001", "PID: ACK", "ACK"].map(String::from));
        assert_eq!(got, expected);
    })
}

#[test]
fn usb_low_speed() -> TestResult {
    use programs::usb;
    // The link on SM0 drives D- GPIO 8 and D+ GPIO 9, looped back to the
    // inputs for its end of packet detector and the receiver on SM1.
    // 3 clocks a step, 11 steps a bit: 1.5 Mbit/s at 49.5 Msamples/s.
    let (link, rx) = (usb::half_duplex(11, 3, 5), usb::rx(11, 5));
    let setup = [0x80u8, 0x06, 0x00, 0x01, 0x00, 0x00, 0x12, 0x00];
    let packets: Vec<Vec<u8>> = vec![
        vec![0x2D, 0x00, 0x10], // SETUP to address 0, endpoint 0
        [&[0xC3][..], &setup, &usb::crc16(&setup)].concat(),
        vec![0xD2], // ACK
        [&[0x4B][..], &[0xFF, 0xFF, 0xFF, 0xFD][..], &usb::crc16(&[0xFF, 0xFF, 0xFF, 0xFD])].concat(),
    ];
    with_chip(|mut h| {
        h.load_into(0b01, &link);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, ..Pins::default() };
        h.configure(0, &link, SmSetup { clkdiv: 2, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 2, pins });
        h.exec(0, instr!(set(pins, 1))); // idle J
        h.external = Some(Box::new(|chip, _| chip.ui_in = (chip.ui_in & !0b1_1000) | (chip.uo_out & 0b11) << 3));
        let lines = capture(&mut h, vec![output(0), output(1)]);
        h.ticks(10);
        h.enable(0b11);
        let mut sink = Vec::new();
        for p in &packets {
            feed(&mut h, 0, &usb::frame(p), |h| {
                drain(h, 1, &mut sink);
                drain(h, 0, &mut sink);
            });
            for _ in 0..8 {
                h.ticks(200);
                drain(&mut h, 1, &mut sink);
                drain(&mut h, 0, &mut sink);
            }
        }
        let got = sigrok(
            "usb",
            &lines.borrow(),
            49_500_000,
            "usb_signalling:dp=1:dm=0:signalling=low-speed,usb_packet:signalling=low-speed",
            "usb_packet",
        );
        // The decoder checks CRC5 and CRC16 and NRZI with stuff bits.
        let crc = |p: &[u8]| u16::from_le_bytes([p[p.len() - 2], p[p.len() - 1]]);
        let mut expected: Vec<String> = ["SYNC: 00000001", "PID: SETUP", "Address: 0", "Endpoint: 0", "CRC5: 0x02", "SETUP ADDR 0 EP 0", "SYNC: 00000001", "PID: DATA0"]
            .map(String::from)
            .to_vec();
        expected.extend(setup.iter().map(|b| format!("Databyte: {b:02X}")));
        expected.push(format!("CRC16: 0x{:04X}", crc(&packets[1])));
        expected.extend(["DATA0 [ 80 06 00 01 00 00 12 00 ]", "SYNC: 00000001", "PID: ACK", "ACK", "SYNC: 00000001", "PID: DATA1"].map(String::from));
        expected.extend(["FF", "FF", "FF", "FD"].map(|b| format!("Databyte: {b}")));
        expected.push(format!("CRC16: 0x{:04X}", crc(&packets[3])));
        expected.push("DATA1 [ FF FF FF FD ]".into());
        assert_eq!(got, expected);
    })
}

#[test]
fn sae_j1850_vpw() -> TestResult {
    use programs::j1850;
    // A mode 0x22 request and its answer (this version of the decoder
    // fails on mode 1 frames with data).
    let messages: [&[u8]; 2] = [&[0x6C, 0x10, 0xF1, 0x22, 0x40, 0x00], &[0x6C, 0xF1, 0x10, 0x62, 0x40, 0x00, 0x12]];
    let program = j1850::tx();
    with_chip(|mut h| {
        h.load(&program);
        // 10 clocks a step instead of 4 us: 2.5 Msamples/s.
        h.configure(0, &program, SmSetup { clkdiv: 9, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        let line = capture(&mut h, vec![output(0)]);
        h.ticks(1000);
        h.enable(1);
        for m in messages {
            feed(&mut h, 0, &j1850::frame(m), |_| {});
        }
        h.ticks(60_000);
        let got = sigrok("sae_j1850_vpw", &line.borrow(), 2_500_000, "sae_j1850_vpw:data=0", "sae_j1850_vpw=sof:byte:ifs:warn");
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

#[test]
fn flexray() -> TestResult {
    use programs::flexray;
    let tx = flexray::tx(6, 8);
    let payload = [0xCA, 0xFE, 0x00, 0x42];
    with_chip(|mut h| {
        h.load(&tx);
        // One clock a step, 6 steps a bit: 10 Mbit/s at 60 Msamples/s.
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 3)));
        // RxD of the transceiver: TxD while TxEN is low, else idle high.
        let bus: Probe = Box::new(|chip| chip.uo_out & 0b10 != 0 || chip.uo_out & 1 == 1);
        let line = capture(&mut h, vec![bus]);
        h.ticks(300);
        h.set_quad(true);
        h.enable(1);
        h.write_burst(reg::txf(0), &flexray::frame(flexray::CHANNEL_A, flexray::header(17, true, true, 2, 9), &payload));
        h.ticks(6 * 130 + 300);
        let got = sigrok("flexray", &line.borrow(), 60_000_000, "flexray:channel=0:channel_type=A:bitrate=10000000", "flexray=fields:warnings");
        let crc = flexray::frame_crc(flexray::CHANNEL_A, &[&flexray::header(17, true, true, 2, 9)[..], &payload].concat());
        let mut expected: Vec<String> = [
            "Transmission start sequence",
            "FSS",
            "Reserved bit: 0",
            "Payload preamble indicator: 0",
            "Null frame indicator: data frame",
            "Sync frame indicator: 1",
            "Startup frame indicator: 1",
            "Frame ID: 17",
            "Payload length: 2",
            "Header CRC: 0x569 (OK)",
            "Cycle: 9",
        ]
        .map(String::from)
        .to_vec();
        expected.extend(payload.iter().enumerate().map(|(i, b)| format!("Data byte {i}: 0x{b:02x}")));
        // Both CRCs checked by the decoder.
        expected.extend([format!("Frame CRC: 0x{crc:X} (OK)"), "Frame end sequence".into(), "Channel idle delimiter".into()]);
        assert_eq!(got, expected);
    })
}

#[test]
fn sd_bus_commands() -> TestResult {
    use programs::sd::{self, Response};
    let program = sd::bus();
    with_chip(|mut h| {
        h.load(&program);
        // DAT0 on GPIO 0, CMD on GPIO 1, CLK on GPIO 2; 2 clocks a step,
        // CLK at 15 MHz (sample rate as in the chip: 60 Msamples/s).
        let pins = Pins { out_base: 1, set_base: 1, in_base: 0, jmp_pin: 1, side_base: 2 };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        // CMD pulled up when nobody drives it.
        h.external = Some(Box::new(|chip, _| {
            let cmd = chip.uio_oe & 0b10 == 0 || chip.uio_out & 0b10 != 0;
            chip.uio_in = (chip.uio_in & !0b11) | u8::from(cmd) << 1 | 1;
        }));
        let cmd: Probe = Box::new(|chip| chip.uio_oe & 0b10 == 0 || chip.uio_out & 0b10 != 0);
        let clk: Probe = Box::new(|chip| chip.uio_out & 0b100 != 0);
        let lines = capture(&mut h, vec![cmd, clk]);
        h.set_quad(true);
        h.enable(1);
        let commands = [(0u8, 0u32, "GO_IDLE_STATE (0)"), (8, 0x1AA, "SEND_IF_COND (8)"), (55, 0, "APP_CMD (55)"), (41, 0x40FF_8000, "Unknown (41)"), (17, 0x200, "READ_SINGLE_BLOCK (17)")];
        for (index, arg, _) in commands {
            h.write_burst(reg::txf(0), &sd::transaction(index, arg, Response::None, 0));
            h.ticks(4 * 60 + 200);
        }
        // No card answers: the decoder takes some commands for the
        // responses it expects, but decodes each command's fields.
        let got = sigrok("sd_bus_commands", &lines.borrow(), 60_000_000, "sdcard_sd:cmd=0:clk=1", "sdcard_sd");
        let fields: Vec<&String> = got.iter().filter(|t| ["Command:", "Argument:", "CRC:"].iter().any(|p| t.starts_with(p))).collect();
        let expected: Vec<String> = commands
            .iter()
            .flat_map(|&(index, arg, name)| {
                let crc = sd::command(index, arg)[5] >> 1;
                [format!("Command: {name}"), format!("Argument: 0x{arg:08x}"), format!("CRC: 0x{crc:x}")]
            })
            .collect();
        assert_eq!(fields, expected.iter().collect::<Vec<_>>());
    })
}

#[test]
fn sd_spi_commands() -> TestResult {
    use programs::{sd, spi};
    let program = spi::master_mode(0, 2, 2, 8);
    with_chip(|mut h| {
        h.load(&program);
        // MOSI on GPIO 8, SCK on GPIO 9; MISO (input GPIO 8) answers R1
        // 0x01 to every command, after a byte of 0xFF.
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() } });
        let lines = capture(&mut h, vec![output(0), output(1), input(0)]);
        let (mut sck, mut bit, mut byte, mut count) = (false, 0u32, 0u8, 0usize);
        h.external = Some(Box::new(move |chip, _| {
            let now = out_pin(chip, 1);
            if now && !sck {
                bit += 1;
                if bit == 8 {
                    bit = 0;
                    count += 1;
                }
            }
            if !now && sck || bit == 0 {
                // The byte after the 6 command bytes and one byte of 0xFF.
                byte = if count % 8 == 7 { 0x01 } else { 0xFF };
            }
            sck = now;
            drive(chip, 0, byte >> (7 - bit) & 1 == 1);
        }));
        h.enable(1);
        let commands = [(0u8, 0u32), (8, 0x1AA), (55, 0), (41, 0x4000_0000), (17, 0x200)];
        let mut sink = Vec::new();
        for (index, arg) in commands {
            feed(&mut h, 0, &sd::spi_command(index, arg, 2), |h| drain(h, 0, &mut sink));
        }
        feed(&mut h, 0, &[0xFF << 24], |h| drain(h, 0, &mut sink));
        h.ticks(2000);
        let got = sigrok("sd_spi_commands", &lines.borrow(), 15_000_000, "spi:mosi=0:clk=1:miso=2,sdcard_spi", "sdcard_spi");
        let fields: Vec<&String> = got.iter().filter(|t| ["Command:", "Argument:", "CRC7:", "R1:"].iter().any(|p| t.starts_with(p))).collect();
        let names = ["CMD0 (GO_IDLE_STATE)", "CMD8 (SEND_IF_COND)", "CMD55 (APP_CMD)", "ACMD41 (SD_SEND_OP_COND)", "CMD17 (READ_SINGLE_BLOCK)"];
        let expected: Vec<String> = commands
            .iter()
            .zip(names)
            .flat_map(|(&(index, arg), name)| {
                let crc = sd::command(index, arg)[5] >> 1;
                [format!("Command: {name}"), format!("Argument: 0x{arg:04x}"), format!("CRC7: 0x{crc:x}"), "R1: 0x01".into()]
            })
            .collect();
        assert_eq!(fields, expected.iter().collect::<Vec<_>>());
    })
}

// ------------------------------------------------------------ blind round
//
// The tests above send frames that their author chose. The blind round
// draws them at random instead, from a seed that nobody picks: by default
// the clock at the time of the run, or any string given in
// FERISC_BLIND_SEED (for a held-out round, a public random value published
// after the code is frozen, such as a drand beacon round). The seed is
// printed with every failure, so a failing round can be replayed exactly.
// FERISC_BLIND_ROUNDS sets the number of draws per protocol (default 3).
mod blind {
    use super::*;

    /// splitmix64, seeded by an FNV-1a hash of the seed string and of the
    /// protocol's name: every protocol gets its own stream.
    pub(super) struct Draw {
        state: u64,
        pub seed: String,
    }

    impl Draw {
        pub fn new(protocol: &str) -> Self {
            // One seed for the whole run.
            static SEED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            let seed = SEED
                .get_or_init(|| {
                    std::env::var("FERISC_BLIND_SEED").unwrap_or_else(|_| {
                        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
                        t.as_nanos().to_string()
                    })
                })
                .clone();
            let mut state = 0xcbf2_9ce4_8422_2325u64;
            for b in seed.bytes().chain([0]).chain(protocol.bytes()) {
                state = (state ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
            }
            Draw { state, seed }
        }

        pub fn next(&mut self) -> u64 {
            self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }

        /// Uniform in `lo..=hi`.
        pub fn range(&mut self, lo: u64, hi: u64) -> u64 {
            lo + self.next() % (hi - lo + 1)
        }

        pub fn byte(&mut self) -> u8 {
            self.next() as u8
        }

        pub fn bytes(&mut self, lo: usize, hi: usize) -> Vec<u8> {
            let n = self.range(lo as u64, hi as u64) as usize;
            (0..n).map(|_| self.byte()).collect()
        }
    }

    pub(super) fn rounds() -> usize {
        std::env::var("FERISC_BLIND_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(3)
    }

    /// Runs `round` for each draw; on a failure, names the seed and draw.
    pub(super) fn run(protocol: &str, mut round: impl FnMut(&mut Draw, usize) -> TestResult) -> TestResult {
        let mut d = Draw::new(protocol);
        println!("{protocol}: blind seed {:?}", d.seed);
        for k in 0..rounds() {
            round(&mut d, k).map_err(|e| format!("{protocol}, seed {:?}, draw {k}: {e}", d.seed))?;
        }
        Ok(())
    }

    /// Like `assert_eq!`, as an error that `run` labels with the seed.
    pub(super) fn same<T: PartialEq + std::fmt::Debug>(got: T, expected: T) -> TestResult {
        if got == expected { Ok(()) } else { Err(format!("sigrok read {got:?}\n      expected {expected:?}").into()) }
    }

    /// Runs `f` on a fresh chip and returns its verdict.
    pub(super) fn chip(f: impl FnOnce(Harness<'_>) -> TestResult) -> TestResult {
        let mut verdict = Ok(());
        with_chip(|h| verdict = f(h))?;
        verdict
    }
}

use blind::{chip, run, same};

#[test]
fn blind_uart() -> TestResult {
    use programs::uart;
    let tx = uart::tx(8);
    run("uart", |d, k| {
        let text = d.bytes(1, 24);
        // 8 steps a bit, 1 to 4 clocks a step.
        let clocks = d.range(1, 4) as usize;
        let baud = [9600u64, 19_200, 57_600, 115_200, 1_000_000][d.range(0, 4) as usize];
        chip(|mut h| {
            h.load(&tx);
            h.configure(0, &tx, SmSetup { clkdiv: clocks as u16 - 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
            h.exec(0, instr!(set(pins, 1)));
            let line = capture(&mut h, vec![output(0)]);
            h.enable(1);
            let words: Vec<u32> = text.iter().map(|&b| u32::from(b)).collect();
            feed(&mut h, 0, &words, |_| {});
            // Up to 9 frames still queued after the last write.
            h.ticks(10 * 8 * clocks * 10 + 400);
            let decoder = format!("uart:rx=0:baudrate={baud}");
            let got = sigrok(&format!("blind_uart_{k}"), &line.borrow(), baud * 8 * clocks as u64, &decoder, "uart=rx-data:rx-warning");
            same(got, hex(&text))
        })
    })
}

#[test]
fn blind_spi() -> TestResult {
    use programs::spi;
    run("spi", |d, k| {
        let mode = d.range(0, 3) as u8;
        let bits = [8u8, 12, 16, 24, 32][d.range(0, 4) as usize];
        let n = d.range(1, 6) as usize;
        let words: Vec<u32> = (0..n).map(|_| d.next() as u32 >> (32 - bits)).collect();
        let program = spi::master_mode(mode, 3, 2, bits);
        chip(|mut h| {
            h.load(&program);
            let pins = Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() };
            h.configure(0, &program, SmSetup { clkdiv: 1, pins });
            loopback(&mut h);
            h.enable(1);
            h.ticks(20);
            let lines = capture(&mut h, vec![output(0), output(1), input(0)]);
            feed(&mut h, 0, &words.iter().map(|w| w << (32 - bits)).collect::<Vec<_>>(), |h| {
                while h.read(reg::FSTAT) >> 8 & 1 == 0 {
                    h.read(reg::rxf(0));
                }
            });
            h.ticks(4 * usize::from(bits) * 10 + 200);
            let decoder = format!("spi:mosi=0:clk=1:miso=2:cpol={}:cpha={}:wordsize={bits}", mode >> 1, mode & 1);
            // sigrok prints at least two digits.
            let expected: Vec<String> = words.iter().map(|w| format!("{w:02X}")).collect();
            let name = format!("blind_spi_{k}");
            same(sigrok(&name, &lines.borrow(), 1_000_000, &decoder, "spi=mosi-data"), expected.clone())?;
            same(sigrok(&name, &lines.borrow(), 1_000_000, &decoder, "spi=miso-data"), expected)
        })
    })
}

#[test]
fn blind_i2s() -> TestResult {
    use programs::i2s;
    let program = i2s::tx(16);
    run("i2s", |d, k| {
        let frames: Vec<(u16, u16)> = (0..d.range(1, 6)).map(|_| (d.next() as u16, d.next() as u16)).collect();
        chip(|mut h| {
            h.load(&program);
            h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { side_base: 8, out_base: 10, ..Pins::default() } });
            let lines = capture(&mut h, vec![output(0), output(1), output(2)]);
            for &(l, r) in &frames {
                h.write(reg::txf(0), u32::from(l) << 16 | u32::from(r));
            }
            h.enable(1);
            h.ticks(6 * 128 + 100);
            let got = sigrok(&format!("blind_i2s_{k}"), &lines.borrow(), 6_144_000, "i2s:sck=0:ws=1:sd=2", "i2s=left:right");
            let expected: Vec<String> =
                frames.iter().flat_map(|&(l, r)| [format!("Left channel: {l:08x}"), format!("Right channel: {r:08x}")]).collect();
            // The frame after the last one repeats it (the FIFO is empty):
            // compare the frames sent.
            same(got.get(..expected.len()).map(<[String]>::to_vec), Some(expected))
        })
    })
}

#[test]
fn blind_ws2812() -> TestResult {
    use programs::ws2812;
    let program = ws2812::tx(3, 4, 3);
    run("ws2812", |d, k| {
        let colours: Vec<(u8, u8, u8)> = (0..d.range(1, 6)).map(|_| (d.byte(), d.byte(), d.byte())).collect();
        chip(|mut h| {
            h.load(&program);
            h.configure(0, &program, SmSetup { clkdiv: 7, pins: Pins { side_base: 8, ..Pins::default() } });
            let line = capture(&mut h, vec![output(0)]);
            for &(r, g, b) in &colours {
                h.write(reg::txf(0), ws2812::rgb(r, g, b));
            }
            h.enable(1);
            h.ticks(colours.len() * 32 * 80 + 4000);
            let got = sigrok(&format!("blind_ws2812_{k}"), &line.borrow(), 64_000_000, "rgb_led_ws281x:din=0", "rgb_led_ws281x=rgb");
            same(got, colours.iter().map(|&(r, g, b)| format!("#{r:02x}{g:02x}{b:02x}")).collect())
        })
    })
}

#[test]
fn blind_dmx512() -> TestResult {
    use programs::dmx512;
    let tx = dmx512::tx();
    run("dmx512", |d, k| {
        let slots = d.bytes(1, 16);
        // Null start code: sigrok shows slot data for dimmer packets only.
        let start = 0u8;
        chip(|mut h| {
            h.load(&tx);
            h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
            h.exec(0, instr!(set(pins, 1)));
            let line = capture(&mut h, vec![output(0)]);
            h.enable(1);
            let words: Vec<u32> =
                [slots.len() as u32 - 1 + 1, u32::from(start)].into_iter().chain(slots.iter().map(|&b| u32::from(b))).collect();
            feed(&mut h, 0, &words, |_| {});
            h.ticks(2 * (1300 + 44 * (slots.len() + 1)));
            let decoders = "uart:rx=0:baudrate=250000:stop_bits=2,dmx512:format=hex:show_zero=yes";
            let got = sigrok(&format!("blind_dmx512_{k}"), &line.borrow(), 2_000_000, decoders, "dmx512=startcode:chan_data:break:error");
            let mut expected = vec!["BREAK".to_string(), format!("STARTCODE {start:02X}")];
            expected.extend(slots.iter().enumerate().map(|(i, s)| format!("CHANNEL {}: {s:02X}", i + 1)));
            same(got, expected)
        })
    })
}

#[test]
fn blind_wiegand() -> TestResult {
    use programs::wiegand;
    let tx = wiegand::tx(26, 5, 0);
    run("wiegand", |d, k| {
        let frames: Vec<u32> = (0..d.range(1, 3)).map(|_| d.next() as u32 & 0x3FF_FFFF).collect();
        chip(|mut h| {
            h.load(&tx);
            h.configure(0, &tx, SmSetup { clkdiv: 3, pins: Pins { set_base: 8, ..Pins::default() } });
            h.exec(0, instr!(set(pins, 3)));
            let lines = capture(&mut h, vec![output(0), output(1)]);
            h.enable(1);
            for f in &frames {
                h.write(reg::txf(0), f << 6);
                h.ticks(26 * 136 + 2000);
            }
            let got = sigrok(&format!("blind_wiegand_{k}"), &lines.borrow(), 136_000, "wiegand:d0=0:d1=1:bitwidth_ms=1", "wiegand=bit");
            same(got, frames.iter().flat_map(|f| (0..26).rev().map(move |i| (f >> i & 1).to_string())).collect())
        })
    })
}

#[test]
fn blind_infrared() -> TestResult {
    use programs::ir;
    let tx = ir::tx(1, 2);
    run("infrared", |d, k| {
        let (address, command) = (d.byte(), d.byte());
        let (sirc_cmd, sirc_addr) = (d.range(0, 127) as u8, d.range(0, 31) as u16);
        let (toggle, rc5_addr, rc5_cmd) = (d.range(0, 1) == 1, d.range(0, 31) as u8, d.range(0, 63) as u8);
        let cases = [
            ("nec", ir::nec(address, command), "ir_nec:ir=0", "ir_nec=addr:addr-inv:cmd:cmd-inv:warning", vec![
                format!("Address: 0x{address:02X}"),
                format!("Address#: 0x{:02X}", !address),
                format!("Command: 0x{command:02X}"),
                format!("Command#: 0x{:02X}", !command),
            ]),
            ("sirc", ir::sirc(sirc_cmd, sirc_addr, 5), "ir_sirc:ir=0", "ir_sirc=command:address:warning", vec![
                format!("Command: 0x{sirc_cmd:02X}"),
                format!("Address: 0x{sirc_addr:02X}"),
            ]),
            ("rc5", ir::rc5(toggle, rc5_addr, rc5_cmd), "ir_rc5:ir=0", "ir_rc5=togglebit-0:togglebit-1:address:command", vec![
                format!("Togglebit: {}", u8::from(toggle)),
                format!("Address: {rc5_addr}"),
                format!("Command: {rc5_cmd}"),
            ]),
        ];
        for (name, words, decoder, fields, expected) in cases {
            chip(|mut h| {
                h.load(&tx);
                h.configure(0, &tx, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, ..Pins::default() } });
                let mut last_high: Option<u64> = None;
                h.external = Some(Box::new(move |chip, cycle| {
                    if out_pin(chip, 0) {
                        last_high = Some(cycle);
                    }
                    drive(chip, 1, last_high.is_none_or(|t| cycle - t > 16));
                }));
                let line = capture(&mut h, vec![input(1)]);
                h.ticks(2000);
                h.enable(1);
                feed(&mut h, 0, &words, |_| {});
                let periods: u32 = words.iter().map(|w| (w >> 1) + 1).sum();
                h.ticks(12 * periods as usize + 20_000);
                let got = sigrok(&format!("blind_{name}_{k}"), &line.borrow(), 456_000, decoder, fields);
                // RC5 names its addresses and commands: keep the numbers.
                let got: Vec<String> = got.iter().map(|l| l.split(" (").next().unwrap().to_string()).collect();
                same(got, expected).map_err(|e| format!("{name}: {e}").into())
            })?;
        }
        Ok(())
    })
}

#[test]
fn blind_lin() -> TestResult {
    use programs::lin;
    let tx = lin::tx(8);
    run("lin", |d, k| {
        let id = d.range(0, 0x3B) as u8;
        let data = d.bytes(1, 8);
        chip(|mut h| {
            h.load(&tx);
            h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
            h.exec(0, instr!(set(pins, 1)));
            let line = capture(&mut h, vec![output(0)]);
            h.enable(1);
            let words: Vec<u32> = lin::header(id).into_iter().chain(lin::response(id, &data)).collect();
            feed(&mut h, 0, &words, |_| {});
            h.ticks(8 * 16 * (data.len() + 5) + 400);
            let got = sigrok(&format!("blind_lin_{k}"), &line.borrow(), 307_200, "uart:rx=0:baudrate=19200,lin", "lin");
            let pid = lin::pid(id);
            let mut expected = vec!["Break condition".to_string(), "Sync".into(), format!("ID: {id:02X} Parity: {} (ok)", pid >> 6)];
            expected.extend(data.iter().map(|b| format!("Data: 0x{b:02X}")));
            expected.push(format!("Checksum: 0x{:02X}", lin::checksum(pid, &data, true)));
            same(got, expected)
        })
    })
}

#[test]
fn blind_i2c() -> TestResult {
    use programs::i2c;
    run("i2c", |d, k| {
        // A 7-bit address outside the reserved ones, bytes to write, bytes
        // the target answers.
        let address = d.range(0x08, 0x77) as u8;
        let written = d.bytes(1, 4);
        let answers = d.bytes(1, 3);
        let (controller, target, monitor) = (i2c::controller(4), i2c::target(address, 0), i2c::monitor(0, 2));
        chip(|mut h| {
            let sda = |chip: &Chip<'_>| chip.uio_oe & 0b0101 == 0;
            let scl = |chip: &Chip<'_>| chip.uio_oe & 0b1010 == 0;
            h.external = Some(Box::new(move |chip, _| {
                let lines = u8::from(sda(chip)) | u8::from(scl(chip)) << 1;
                chip.uio_in = lines | lines << 2;
            }));
            h.load_into(0b01, &controller);
            h.load_into(0b10, &target);
            let bus = |base: u8| Pins { set_base: base, out_base: base, in_base: base, jmp_pin: base, ..Pins::default() };
            h.configure(0, &controller, SmSetup { clkdiv: 4, pins: bus(0) });
            h.configure(1, &target, SmSetup { clkdiv: 0, pins: bus(2) });
            h.load_into(0b1000, &monitor);
            h.configure(3, &monitor, SmSetup { clkdiv: 0, pins: Pins { in_base: 2, jmp_pin: 3, ..Pins::default() } });
            for sm in 0..2 {
                h.exec(sm, instr!(set(pins, 0)));
                h.exec(sm, instr!(set(pindirs, 0)));
            }
            h.enable(0b1011);
            h.ticks(100);
            let lines = capture(&mut h, vec![Box::new(sda), Box::new(scl)]);
            for &b in &answers {
                h.write(reg::txf(1), u32::from(b));
            }
            // Write the bytes, then a repeated start and read the answers.
            let a = address << 1;
            let mut words = vec![i2c::write(true, a, false)];
            words.extend(written.iter().map(|&b| i2c::write(false, b, false)));
            words.push(i2c::write(true, a | 1, false));
            words.extend((0..answers.len()).map(|i| i2c::read(i + 1 == answers.len(), i + 1 == answers.len())));
            for &word in &words {
                feed(&mut h, 0, &[word], |_| {});
                h.ticks(1500);
                h.read(reg::rxf(0));
            }
            h.ticks(500);
            let got = sigrok(
                &format!("blind_i2c_{k}"),
                &lines.borrow(),
                10_000_000,
                "i2c:sda=0:scl=1",
                "i2c=start:repeat-start:stop:ack:nack:address-read:address-write:data-read:data-write",
            );
            let mut expected = vec!["Start".to_string(), "Write".into(), format!("Address write: {address:02X}"), "ACK".into()];
            for b in &written {
                expected.extend([format!("Data write: {b:02X}"), "ACK".into()]);
            }
            expected.extend(["Start repeat".to_string(), "Read".into(), format!("Address read: {address:02X}"), "ACK".into()]);
            for (i, b) in answers.iter().enumerate() {
                expected.extend([format!("Data read: {b:02X}"), if i + 1 == answers.len() { "NACK" } else { "ACK" }.into()]);
            }
            expected.push("Stop".into());
            same(got, expected)
        })
    })
}

#[test]
fn blind_can() -> TestResult {
    use programs::can;
    let (tx, rx) = (can::tx(), can::rx(1));
    run("can", |d, k| {
        // Identifiers 0x7F0 and up are forbidden (seven recessive bits).
        let frames: Vec<(u16, Vec<u8>)> = (0..d.range(1, 3)).map(|_| (d.range(0, 0x7EF) as u16, d.bytes(0, 8))).collect();
        chip(|mut h| {
            let bus = |chip: &Chip<'_>| chip.uo_out & 0b11 == 0b11;
            h.external = Some(Box::new(move |chip, _| {
                let level = bus(chip);
                drive(chip, 0, level);
            }));
            h.load_into(0b01, &tx);
            h.load_into(0b10, &rx);
            h.configure(0, &tx, SmSetup { clkdiv: 4, pins: Pins { out_base: 8, set_base: 8, in_base: 8, ..Pins::default() } });
            h.configure(1, &rx, SmSetup { clkdiv: 4, pins: Pins { out_base: 9, set_base: 9, in_base: 8, ..Pins::default() } });
            h.exec(0, instr!(set(pins, 1)));
            h.exec(1, instr!(set(pins, 1)));
            h.ticks(20);
            h.enable(0b11);
            let line = capture(&mut h, vec![Box::new(bus)]);
            for (id, data) in &frames {
                let bits = can_frame(*id, data);
                h.write(reg::txf(0), bits.len() as u32 - 1);
                for chunk in bits.chunks(32) {
                    h.write(reg::txf(0), chunk.iter().enumerate().fold(0, |w, (i, &b)| w | u32::from(b) << (31 - i)));
                }
                h.ticks(50 * (bits.len() * 5 / 4 + 45));
                while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                    h.read(reg::rxf(1));
                }
                while h.read(reg::FSTAT) >> 8 & 1 == 0 {
                    h.read(reg::rxf(0));
                }
            }
            let got = sigrok(&format!("blind_can_{k}"), &line.borrow(), 50_000_000, "can:can_rx=0", "can=id:dlc:data:ack-slot:warning");
            let expected: Vec<String> = frames
                .iter()
                .flat_map(|(id, data)| {
                    let mut v = vec![format!("Identifier: {id} (0x{id:x})"), format!("Data length code: {}", data.len())];
                    v.extend(data.iter().enumerate().map(|(i, b)| format!("Data byte {i}: 0x{b:02x}")));
                    v.push("ACK slot: ACK".into());
                    v
                })
                .collect();
            same(got, expected)
        })
    })
}

#[test]
fn blind_flexray() -> TestResult {
    use programs::flexray;
    let tx = flexray::tx(6, 8);
    run("flexray", |d, k| {
        let id = d.range(1, 2047) as u16;
        let (sync, cycle) = (d.range(0, 1) == 1, d.range(0, 63) as u8);
        let startup = sync && d.range(0, 1) == 1;
        let payload = d.bytes(0, 8);
        let payload = payload[..payload.len() / 2 * 2].to_vec();
        let header = flexray::header(id, sync, startup, (payload.len() / 2) as u8, cycle);
        chip(|mut h| {
            h.load(&tx);
            h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
            h.exec(0, instr!(set(pins, 3)));
            let bus: Probe = Box::new(|chip| chip.uo_out & 0b10 != 0 || chip.uo_out & 1 == 1);
            let line = capture(&mut h, vec![bus]);
            h.ticks(300);
            h.set_quad(true);
            h.enable(1);
            h.write_burst(reg::txf(0), &flexray::frame(flexray::CHANNEL_A, header, &payload));
            h.ticks(6 * (10 * (payload.len() + 8) + 30) + 300);
            let got = sigrok(&format!("blind_flexray_{k}"), &line.borrow(), 60_000_000, "flexray:channel=0:channel_type=A:bitrate=10000000", "flexray=fields:warnings");
            let crc = flexray::frame_crc(flexray::CHANNEL_A, &[&header[..], &payload].concat());
            let hcrc = flexray::header_crc(sync, startup, id, (payload.len() / 2) as u8);
            let mut expected: Vec<String> = vec![
                "Transmission start sequence".into(),
                "FSS".into(),
                "Reserved bit: 0".into(),
                "Payload preamble indicator: 0".into(),
                "Null frame indicator: data frame".into(),
                format!("Sync frame indicator: {}", u8::from(sync)),
                format!("Startup frame indicator: {}", u8::from(startup)),
                format!("Frame ID: {id}"),
                format!("Payload length: {}", payload.len() / 2),
                format!("Header CRC: 0x{hcrc:X} (OK)"),
                format!("Cycle: {cycle}"),
            ];
            expected.extend(payload.iter().enumerate().map(|(i, b)| format!("Data byte {i}: 0x{b:02x}")));
            expected.extend([format!("Frame CRC: 0x{crc:X} (OK)"), "Frame end sequence".into(), "Channel idle delimiter".into()]);
            same(got, expected)
        })
    })
}

#[test]
fn blind_modbus() -> TestResult {
    use programs::{modbus, rs485};
    let tx = rs485::tx(8, 9);
    run("modbus", |d, k| {
        let (slave, start, count) = (d.range(1, 247) as u8, d.range(0, 9999) as u16, d.range(1, 4) as u16);
        let request = modbus::read_holding_registers(slave, start, count);
        let values: Vec<u16> = (0..count).map(|_| d.next() as u16).collect();
        let mut body = vec![slave, 0x03, (2 * count) as u8];
        body.extend(values.iter().flat_map(|v| v.to_be_bytes()));
        let response = modbus::frame(&body);
        chip(|mut h| {
            h.load_into(0b11, &tx);
            for (sm, base) in [(0, 8), (1, 10)] {
                let pins = Pins { out_base: base, set_base: base, side_base: base + 1, ..Pins::default() };
                h.configure(sm, &tx, SmSetup { clkdiv: 1, pins });
                h.exec(sm, instr!(set(pins, 1)));
            }
            let lines = capture(&mut h, vec![output(0), output(2)]);
            h.enable(0b11);
            for (sm, f) in [(0, &request[..]), (1, &response)] {
                feed(&mut h, sm, &modbus::words(f), |_| {});
                h.ticks(16 * 11 * 16 + 1000);
            }
            let got = sigrok(&format!("blind_modbus_{k}"), &lines.borrow(), 307_200, "uart:tx=0:rx=1:baudrate=19200:parity=even,modbus", "modbus");
            let mut expected = vec![
                format!("Slave ID: {slave}"),
                "Function 3: Read Holding Registers".to_string(),
                format!("Start at address 0x{start:X} / {}", 30001 + u32::from(start)),
                format!("Read {count} units of data"),
                "CRC correct".into(),
                format!("Slave ID: {slave}"),
                "Function 3: Read Holding Registers".into(),
                format!("Byte count: {}", 2 * count),
            ];
            expected.extend(values.iter().map(|v| format!("0x{v:04X} / {v}")));
            expected.push("CRC correct".into());
            same(got, expected)
        })
    })
}

// Protocols whose programs were written for the decoders sigrok has.

#[test]
fn maple_bus() -> TestResult {
    use programs::maple;
    // Phases of 6 clocks: 2 Mbit/s (500 ns a bit) at 12 Msamples/s.
    let tx = maple::host_tx(6);
    let frames = [
        maple::frame(maple::command::DEVICE_INFO_REQUEST, 0x20, 0x00, &[]),
        maple::frame(maple::command::GET_CONDITION, 0x20, 0x00, &[0x0000_0001]),
        maple::frame(maple::command::BLOCK_WRITE, 0x01, 0x00, &[0x0000_0002, 0x0000_0000, 0xDEAD_BEEF]),
    ];
    with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 3)));
        let lines = capture(&mut h, vec![output(0), output(1)]);
        h.enable(1);
        h.ticks(50);
        for f in &frames {
            feed(&mut h, 0, f, |_| {});
            h.ticks(f[0] as usize * 12 + 400);
        }
        h.ticks(2000);
        let got = sigrok("maple_bus", &lines.borrow(), 12_000_000, "maple_bus:sdcka=0:sdckb=1", "maple_bus=fields:warnings");
        // Header bytes as the decoder names them (length first), the data
        // bytes, and the checksum it recomputes; no warning.
        let mut expected = Vec::new();
        for (cmd, dst, data) in [
            (maple::command::DEVICE_INFO_REQUEST, 0x20, &[][..]),
            (maple::command::GET_CONDITION, 0x20, &[0x0000_0001][..]),
            (maple::command::BLOCK_WRITE, 0x01, &[0x0000_0002, 0x0000_0000, 0xDEAD_BEEF][..]),
        ] {
            let bytes = maple::frame_bytes(cmd, dst, 0x00, data);
            let names = ["Size", "SrcAP", "DstAP", "Cmd"];
            for (i, b) in bytes.iter().enumerate() {
                let name = if i < 4 { names[i] } else if i + 1 == bytes.len() { "Cksum" } else { "Data" };
                expected.push(format!("{name}: {b:02X}"));
            }
        }
        assert_eq!(got, expected);
        let marks = sigrok("maple_bus_marks", &lines.borrow(), 12_000_000, "maple_bus:sdcka=0:sdckb=1", "maple_bus=bits");
        let marks: Vec<&String> = marks.iter().filter(|m| !m.starts_with("Bit")).collect();
        assert_eq!(marks, ["Start pattern", "End pattern"].repeat(3));
    })
}

#[test]
fn ac97_link() -> TestResult {
    use programs::ac97;
    // BIT_CLK GPIO 8, SDATA_OUT GPIO 9, SYNC GPIO 10; the codec drives
    // SDATA_IN on input GPIO 8. Steps of 3 clocks: a bit is 6 clocks,
    // 12.288 MHz at 73.728 Msamples/s.
    let link = ac97::link();
    let request = [Some(ac97::command(0x26, true)), Some(0), None, None, None, None, None, None, None, None, None, None];
    let write = [Some(ac97::command(0x02, false)), Some(ac97::command_data(0x0808)), Some(0x12345), Some(0xFEDCB), None, None, None, None, None, None, None, None];
    let reply: [Option<u32>; 12] = [Some(0x26 << 12), Some(0x000F << 4), Some(0x0ABCD), Some(0x01234), None, None, None, None, None, None, None, None];
    let codec_bits = ac97::frame_bits(&reply);
    with_chip(|mut h| {
        h.load(&link);
        h.configure(0, &link, SmSetup { clkdiv: 2, pins: Pins { side_base: 8, out_base: 9, in_base: 8, ..Pins::default() } });
        // The codec: SYNC read as BIT_CLK falls; the bit after SYNC is
        // first seen high starts a frame, driven from the next rising edge.
        let (mut clk, mut sync_seen, mut pos) = (false, [false; 2], None::<usize>);
        h.external = Some(Box::new(move |chip, _| {
            let c = out_pin(chip, 0);
            if clk && !c {
                sync_seen = [sync_seen[1], out_pin(chip, 2)];
                if sync_seen == [false, true] {
                    pos = Some(0);
                }
            }
            if !clk && c {
                if let Some(k) = pos {
                    drive(chip, 0, codec_bits.get(k).copied().unwrap_or(false));
                    pos = Some(k + 1);
                }
            }
            clk = c;
        }));
        let lines = capture(&mut h, vec![output(0), output(2), output(1), input(0)]);
        let words = ac97::frames(&[request, write, request]);
        h.enable(1);
        let mut rx = Vec::new();
        feed(&mut h, 0, &words, |h| drain(h, 0, &mut rx));
        h.ticks(400);
        drain(&mut h, 0, &mut rx);
        let out = sigrok("ac97", &lines.borrow(), 73_728_000, "ac97:sync=1:clk=0:out=2:in=3", "ac97=slots-out:errors:warnings");
        assert_eq!(
            out,
            [
                "READY: 1", "VALID: c00", "CODEC: 0", "READ", "ADDR: 26", "DATA:    0",
                "READY: 1", "VALID: f00", "CODEC: 0", "WRITE", "ADDR:  2", "DATA:  808", "12345", "fedcb",
                "READY: 1", "VALID: c00", "CODEC: 0", "READ", "ADDR: 26", "DATA:    0",
            ]
        );
        // The codec's frames, as sigrok reads SDATA_IN and as the chip did.
        let codec = sigrok("ac97_in", &lines.borrow(), 73_728_000, "ac97:sync=1:clk=0:out=2:in=3", "ac97=slots-in");
        let reply_ann = ["READY: 1", "VALID: f00", "CODEC: 0", "ADDR: 26", "REQ:   0", "DATA:    f", "0abcd", "01234"];
        assert_eq!(codec, reply_ann.repeat(3));
        let frames = ac97::slots_in(&rx);
        assert!(frames.len() >= 3, "{} frames read", frames.len());
        for (tag, slots) in &frames[..3] {
            assert_eq!(*tag, 0xF800);
            assert_eq!(slots[..4], [0x26 << 12, 0x000F << 4, 0x0ABCD, 0x01234]);
        }
    })
}

#[test]
fn aud_trace() -> TestResult {
    use programs::aud;
    // AUDCK GPIO 8, AUDATA0..3 GPIO 9..12, AUDSYNC GPIO 13.
    let addresses = [0x0C00_1234u32, 0x8C01_10F0, 0xA000_0000, 0x0000_0004];
    let tx = aud::trace(8, 4);
    with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, out_base: 9, set_base: 13, ..Pins::default() } });
        let lines = capture(&mut h, vec![output(0), output(5), output(4), output(3), output(2), output(1)]);
        h.enable(1);
        for a in addresses {
            h.write(reg::txf(0), a);
        }
        h.ticks(4 * 12 * 8 + 200);
        let got = sigrok("aud", &lines.borrow(), 60_000_000, "aud:audck=0:naudsync=1:audata3=2:audata2=3:audata1=4:audata0=5", "aud");
        let expected: Vec<String> = addresses.iter().map(|a| format!("0x{a:08X}")).collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn remote_encoders() -> TestResult {
    use programs::ook::{self, Tri};
    // T = 7 steps at CLKDIV 1 (14 clocks): 350 us at 40,000 samples/s.
    let tx = ook::encoder(7);
    let pt = [Tri::Zero, Tri::One, Tri::Float, Tri::Float, Tri::Zero, Tri::Zero, Tri::One, Tri::Float, Tri::Zero, Tri::One, Tri::One, Tri::Zero];
    for (name, words, coding) in [
        ("pt2262", [ook::pt2262_words(&pt), ook::pt2262_words(&pt)].concat(), "SC52x2/HX22x2"),
        ("ev1527", [ook::ev1527_frame_words(0x5A3C1_2), ook::ev1527_frame_words(0x5A3C1_2)].concat(), "xx1527"),
    ] {
        with_chip(|mut h| {
            h.load(&tx);
            h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { set_base: 8, ..Pins::default() } });
            let line = capture(&mut h, vec![output(0)]);
            h.enable(1);
            feed(&mut h, 0, &words, |_| {});
            h.ticks(2 * 128 * 14 + 2000);
            let bits = sigrok(name, &line.borrow(), 40_000, &format!("rc_encode:data=0:linecoding={coding}"), "rc_encode=bits");
            let words = sigrok(&format!("{name}_words"), &line.borrow(), 40_000, &format!("rc_encode:data=0:linecoding={coding}"), "rc_encode=code-words");
            let mut want: Vec<String> = if coding == "xx1527" {
                (0..24).rev().map(|i| (0x5A3C12 >> i & 1).to_string()).collect()
            } else {
                pt.iter().map(|t| match t { Tri::Zero => "0", Tri::One => "1", Tri::Float => "f" }.to_string()).collect()
            };
            want.push("Sync".into());
            assert_eq!(bits, [want.clone(), want].concat());
            if coding == "xx1527" {
                // The decoder takes the first bit as address bit 0.
                let addr = (0x5A3C1u32).reverse_bits() >> 12;
                let addr = format!("Address 0x{:X} {:X} {:X}", addr & 0xFF, addr >> 8 & 0xFF, addr >> 16);
                let keys = " K0 = 0, K1 = 0, K2 = 1, K3 = 0".to_string();
                assert_eq!(words, [addr.clone(), keys.clone(), addr, keys]);
            }
        })?;
    }
    Ok(())
}

#[test]
fn stepper_motor() -> TestResult {
    use programs::stepper;
    // STEP GPIO 8, DIR GPIO 9; steps of 50 clocks (CLKDIV 49): 1 us at
    // 50 Msamples/s. 1,000 then 2,000 steps/s forward, 5,000 back.
    let tx = stepper::steps(10);
    let segments = [stepper::segment(true, 3, 990), stepper::segment(true, 4, 490), stepper::segment(false, 5, 190)];
    with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 49, pins: Pins { side_base: 8, out_base: 9, ..Pins::default() } });
        let lines = capture(&mut h, vec![output(0), output(1)]);
        h.enable(1);
        feed(&mut h, 0, &segments, |_| {});
        h.ticks(50 * (3 * 1000 + 4 * 500 + 5 * 200 + 500));
        let speeds = sigrok("stepper", &lines.borrow(), 50_000_000, "stepper_motor:step=0:dir=1", "stepper_motor=speeds");
        let positions = sigrok("stepper_pos", &lines.borrow(), 50_000_000, "stepper_motor:step=0:dir=1", "stepper_motor=positions");
        // A step's speed and position are given at the next step; the
        // last step of a segment is 3 steps (3 us) longer.
        let mut want = vec!["1000 steps/s", "1000 steps/s", "997 steps/s"];
        want.extend(["2000 steps/s", "2000 steps/s", "2000 steps/s", "1988 steps/s"]);
        want.extend(["5000 steps/s"; 4]);
        assert_eq!(speeds, want);
        let want: Vec<String> = [1, 2, 3, 4, 5, 6, 7, 6, 5, 4, 3].iter().map(|p| format!("{p} steps")).collect();
        assert_eq!(positions, want);
    })
}

#[test]
fn st7735_display() -> TestResult {
    use programs::st7735::{self, cmd, command, data};
    // SCK GPIO 8, CS GPIO 9, MOSI GPIO 10, D/C GPIO 11; SCK = clk / 4:
    // 15 MHz at 60 Msamples/s.
    let tx = st7735::write(2);
    let bytes = [
        command(cmd::SWRESET), command(cmd::SLPOUT), command(cmd::COLMOD), data(0x05),
        command(cmd::CASET), data(0), data(2), data(0), data(129),
        command(cmd::RAMWR), data(0xF8), data(0x00), data(0x07), data(0xE0),
        command(cmd::DISPON),
    ];
    with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, out_base: 10, set_base: 11, ..Pins::default() } });
        let lines = capture(&mut h, vec![output(1), output(0), output(2), output(3)]);
        h.enable(1);
        feed(&mut h, 0, &bytes, |_| {});
        h.ticks(400);
        let fields = sigrok("st7735", &lines.borrow(), 60_000_000, "st7735:cs=0:clk=1:mosi=2:dc=3", "st7735=fields");
        assert_eq!(fields, bytes.iter().map(|b| format!("{:02X}", b & 0xFF)).collect::<Vec<_>>());
        // Commands told from data by D/C: each command is named once its
        // parameters are in (the last one has none to wait for).
        let names = sigrok("st7735_desc", &lines.borrow(), 60_000_000, "st7735:cs=0:clk=1:mosi=2:dc=3", "st7735=descriptions");
        assert_eq!(
            names,
            ["SWRESET: Software reset", "SLPOUT: Sleep out & booster on", "COLMOD: Interface pixel format", "CASET: Column address set", "RAMWR: Memory write"]
        );
    })
}

#[test]
fn iso14443a_reader() -> TestResult {
    use programs::iso14443a as nfc;
    // Bits of 24 clocks (quarters of 6): 106 kbit/s at 2.544 Msamples/s.
    let tx = nfc::reader_tx(6);
    let frames = [nfc::short_frame_bits(nfc::REQA), nfc::frame_bits(&nfc::ANTICOLLISION_CL1), nfc::frame_bits(&nfc::HLTA)];
    with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        h.ticks(100);
        for f in &frames {
            feed(&mut h, 0, &nfc::frame(f), |_| {});
            h.ticks(f.len() * 24 + 300);
        }
        let got = sigrok("iso14443a", &line.borrow(), 2_544_000, "miller:data=0:baudrate=106000", "miller=bitstrings");
        // The start of communication (a 0), then the frame's bits, in groups of 4.
        let expected: Vec<String> = frames
            .iter()
            .map(|f| {
                let bits: Vec<char> = std::iter::once('0').chain(f.iter().map(|&b| if b { '1' } else { '0' })).collect();
                bits.chunks(4).map(|c| c.iter().collect::<String>()).map(|g| if g.len() == 4 { g + " " } else { g }).collect()
            })
            .collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn dsi_lighting() -> TestResult {
    use programs::dsi;
    // Half bits of 16 clocks: 600 bit/s (1,666.7 us bits) at 19,200
    // samples/s, in both polarities.
    let levels = [0x00u8, 0x80, 0xFF, 0x3C, 0xA5];
    for (idle_high, polarity) in [(true, "active-low"), (false, "active-high")] {
        let tx = dsi::tx(8, idle_high);
        with_chip(|mut h| {
            h.load(&tx);
            h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
            if idle_high {
                h.exec(0, instr!(set(pins, 1)));
            }
            let line = capture(&mut h, vec![output(0)]);
            h.enable(1);
            for l in levels {
                h.write(reg::txf(0), u32::from(l) << 24);
            }
            h.ticks(5 * 2 * 16 * 12 + 400);
            let got = sigrok(&format!("dsi_{polarity}"), &line.borrow(), 19_200, &format!("dsi:dsi=0:polarity={polarity}"), "dsi=raw-vals");
            let expected: Vec<String> = levels.iter().flat_map(|l| ["Startbit: 0".to_string(), format!("Data: {l:02X}")]).collect();
            assert_eq!(got, expected, "{polarity}");
        })?;
    }
    Ok(())
}

#[test]
fn commodore_iec() -> TestResult {
    use programs::iec;
    // ATN, CLK and DATA drivers on GPIO 8, 9, 10 (high = line pulled); the
    // DATA line on input GPIO 8. Steps of 8 clocks, 4 clocks a microsecond
    // (4 Msamples/s): 60 us phases. A disk drive at device 8 listens.
    const US: u32 = 4;
    let tx = iec::controller(30);
    let mut words = vec![iec::command(iec::listen(8), true), iec::command(iec::open(2), false)];
    words.extend(iec::transfer(b"0:TEST,S,W"));
    words.extend([iec::command(iec::listen(8), true), iec::command(iec::data_channel(2), false)]);
    words.extend(iec::transfer(b"HELLO"));
    words.extend([iec::command(iec::listen(8), true), iec::command(iec::close(2), true), iec::command(iec::UNLISTEN, false)]);
    let received = Rc::new(RefCell::new(Vec::<(bool, bool, u8)>::new()));
    with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 7, pins: Pins { out_base: 8, set_base: 9, in_base: 8, ..Pins::default() } });
        // The listener: holds DATA while busy, releases it 20 us after
        // the talker releases CLK, answers EOI after 200 us without CLK,
        // reads a bit when CLK is released and accepts each byte.
        #[derive(Clone, Copy, PartialEq)]
        enum St { Idle, Busy, Ready(u32), Eoi(u32), Bits(u8, u8), Ack(u32) }
        let (mut st, mut timer, mut pull, mut eoi, mut clk_was) = (St::Idle, 0u32, false, false, true);
        let log = received.clone();
        h.external = Some(Box::new(move |chip, _| {
            let atn = !out_pin(chip, 0);
            let clk = !out_pin(chip, 1);
            let data = !(out_pin(chip, 2) || pull);
            timer += 1;
            st = match st {
                // ATN pulled: answer within 20 us.
                St::Idle if !atn => St::Ack(20 * US),
                St::Ack(0) => { pull = true; St::Busy }
                St::Ack(n) => St::Ack(n - 1),
                // CLK released: ready for data 20 us later.
                St::Busy if clk && !clk_was => { timer = 0; St::Ready(20 * US) }
                St::Ready(0) => { pull = false; timer = 0; St::Eoi(0) }
                St::Ready(n) => St::Ready(n - 1),
                // CLK pulled before 200 us: bits; else EOI, DATA pulled 60 us.
                St::Eoi(0) if !clk => St::Bits(0, 0),
                St::Eoi(0) if timer > 200 * US => { eoi = true; pull = true; St::Eoi(60 * US) }
                St::Eoi(1) => { pull = false; St::Eoi(0) }
                St::Eoi(n) if n > 0 => St::Eoi(n - 1),
                St::Bits(n, b) if clk && !clk_was => St::Bits(n + 1, b | u8::from(data) << n),
                St::Bits(8, b) if !clk => {
                    log.borrow_mut().push((!atn, eoi, b));
                    eoi = false;
                    pull = true;
                    St::Busy
                }
                s => s,
            };
            // ATN released after UNLISTEN: the drive lets DATA go.
            if atn && st == St::Busy && log.borrow().last().is_some_and(|&(a, _, b)| a && b == iec::UNLISTEN) {
                pull = false;
                st = St::Idle;
            }
            clk_was = clk;
            let data = !(out_pin(chip, 2) || pull);
            drive(chip, 0, data);
        }));
        let line = |n: u8| -> Probe { Box::new(move |chip| !out_pin(chip, n)) };
        let lines = capture(&mut h, vec![Box::new(move |chip: &Chip<'_>| chip.ui_in >> 3 & 1 == 1), line(1), line(0)]);
        h.enable(1);
        feed(&mut h, 0, &words, |_| {});
        h.ticks(300_000);
        let got = sigrok("iec", &lines.borrow(), 4_000_000, "ieee488:dio1=0:clk=1:atn=2:iec_periph=yes", "ieee488=gpib:eois:texts:periphs:warnings");
        let text = |t: &str| t.chars().map(String::from).collect::<Vec<_>>();
        let mut want: Vec<String> = ["Listen 8", "Disk 0", "Secondary 242", "Open 2"].map(String::from).to_vec();
        want.extend(text("0:TEST,S,W"));
        want.extend(["EOI", "0:TEST,S,W", "Listen 8", "Disk 0", "Secondary 2", "Reopen 2"].map(String::from));
        want.extend(text("HELLO"));
        want.extend(["EOI", "HELLO", "Listen 8", "Disk 0", "Secondary 226", "Close 2", "Unlisten"].map(String::from));
        assert_eq!(got, want);
    })?;
    // The drive model got every byte, with ATN and EOI where they belong.
    let sent: Vec<(bool, bool, u8)> = words.iter().map(|&w| (w & 1 == 1, w & 2 == 2, (w >> 2) as u8)).collect();
    assert_eq!(*received.borrow(), sent);
    Ok(())
}
