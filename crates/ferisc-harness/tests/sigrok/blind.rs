//! The blind round. The tests of the other modules send frames that their
//! author chose. The blind round draws them at random instead, from a seed that
//! nobody picks: by default the clock at the time of the run, or any string given
//! in `FERISC_BLIND_SEED` (for a held-out round, a public random value published
//! after the code is frozen, such as a drand beacon round). The seed is printed
//! with every failure, so a failing round can be replayed exactly.
//! `FERISC_BLIND_ROUNDS` sets the number of draws per protocol (default 3).

use crate::bench::*;

/// splitmix64, seeded by an FNV-1a hash of the seed string and of the
/// protocol's name: every protocol gets its own stream.
struct Draw {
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

fn rounds() -> usize {
    std::env::var("FERISC_BLIND_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(3)
}

/// Runs `round` for each draw; on a failure, names the seed and draw.
fn run(protocol: &str, mut round: impl FnMut(&mut Draw, usize) -> TestResult) -> TestResult {
    let mut d = Draw::new(protocol);
    println!("{protocol}: blind seed {:?}", d.seed);
    for k in 0..rounds() {
        round(&mut d, k).map_err(|e| format!("{protocol}, seed {:?}, draw {k}: {e}", d.seed))?;
    }
    Ok(())
}

/// Like `assert_eq!`, as an error that `run` labels with the seed.
fn same<T: PartialEq + std::fmt::Debug>(got: T, expected: T) -> TestResult {
    if got == expected { Ok(()) } else { Err(format!("sigrok read {got:?}\n      expected {expected:?}").into()) }
}

/// Runs `f` on a fresh chip and returns its verdict.
fn chip(f: impl FnOnce(Harness<'_>) -> TestResult) -> TestResult {
    let mut verdict = Ok(());
    Harness::with_chip(|h| verdict = f(h))?;
    verdict
}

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
            let line = h.capture(vec![Probe::output(0)]);
            h.enable(1);
            let words: Vec<u32> = text.iter().map(|&b| u32::from(b)).collect();
            h.feed(0, &words, |_| {});
            // Up to 9 frames still queued after the last write.
            h.ticks(10 * 8 * clocks * 10 + 400);
            let decoder = format!("uart:rx=0:baudrate={baud}");
            let got = Sigrok::decode(&format!("blind_uart_{k}"), &line.borrow(), baud * 8 * clocks as u64, &decoder, "uart=rx-data:rx-warning");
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
            h.loop_back();
            h.enable(1);
            h.ticks(20);
            let lines = h.capture(vec![Probe::output(0), Probe::output(1), Probe::input(0)]);
            h.feed(0, &words.iter().map(|w| w << (32 - bits)).collect::<Vec<_>>(), |h| {
                h.drain(0, &mut Vec::new());
            });
            h.ticks(4 * usize::from(bits) * 10 + 200);
            let decoder = format!("spi:mosi=0:clk=1:miso=2:cpol={}:cpha={}:wordsize={bits}", mode >> 1, mode & 1);
            // sigrok prints at least two digits.
            let expected: Vec<String> = words.iter().map(|w| format!("{w:02X}")).collect();
            let name = format!("blind_spi_{k}");
            same(Sigrok::decode(&name, &lines.borrow(), 1_000_000, &decoder, "spi=mosi-data"), expected.clone())?;
            same(Sigrok::decode(&name, &lines.borrow(), 1_000_000, &decoder, "spi=miso-data"), expected)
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
            let lines = h.capture(vec![Probe::output(0), Probe::output(1), Probe::output(2)]);
            for &(l, r) in &frames {
                h.write(Reg::txf(0), u32::from(l) << 16 | u32::from(r));
            }
            h.enable(1);
            h.ticks(6 * 128 + 100);
            let got = Sigrok::decode(&format!("blind_i2s_{k}"), &lines.borrow(), 6_144_000, "i2s:sck=0:ws=1:sd=2", "i2s=left:right");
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
            let line = h.capture(vec![Probe::output(0)]);
            for &(r, g, b) in &colours {
                h.write(Reg::txf(0), ws2812::rgb(r, g, b));
            }
            h.enable(1);
            h.ticks(colours.len() * 32 * 80 + 4000);
            let got = Sigrok::decode(&format!("blind_ws2812_{k}"), &line.borrow(), 64_000_000, "rgb_led_ws281x:din=0", "rgb_led_ws281x=rgb");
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
            let line = h.capture(vec![Probe::output(0)]);
            h.enable(1);
            let words: Vec<u32> =
                [slots.len() as u32 - 1 + 1, u32::from(start)].into_iter().chain(slots.iter().map(|&b| u32::from(b))).collect();
            h.feed(0, &words, |_| {});
            h.ticks(2 * (1300 + 44 * (slots.len() + 1)));
            let decoders = "uart:rx=0:baudrate=250000:stop_bits=2,dmx512:format=hex:show_zero=yes";
            let got = Sigrok::decode(&format!("blind_dmx512_{k}"), &line.borrow(), 2_000_000, decoders, "dmx512=startcode:chan_data:break:error");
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
            let lines = h.capture(vec![Probe::output(0), Probe::output(1)]);
            h.enable(1);
            for f in &frames {
                h.write(Reg::txf(0), f << 6);
                h.ticks(26 * 136 + 2000);
            }
            let got = Sigrok::decode(&format!("blind_wiegand_{k}"), &lines.borrow(), 136_000, "wiegand:d0=0:d1=1:bitwidth_ms=1", "wiegand=bit");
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
                let got = Sigrok::decode(&format!("blind_{name}_{k}"), &line.borrow(), 456_000, decoder, fields);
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
            let line = h.capture(vec![Probe::output(0)]);
            h.enable(1);
            let words: Vec<u32> = lin::header(id).into_iter().chain(lin::response(id, &data)).collect();
            h.feed(0, &words, |_| {});
            h.ticks(8 * 16 * (data.len() + 5) + 400);
            let got = Sigrok::decode(&format!("blind_lin_{k}"), &line.borrow(), 307_200, "uart:rx=0:baudrate=19200,lin", "lin");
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
            h.set_external(move |chip, _| {
                let lines = u8::from(sda(chip)) | u8::from(scl(chip)) << 1;
                chip.uio_in = lines | lines << 2;
            });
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
            let lines = h.capture(vec![Probe::new(sda), Probe::new(scl)]);
            for &b in &answers {
                h.write(Reg::txf(1), u32::from(b));
            }
            // Write the bytes, then a repeated start and read the answers.
            let a = address << 1;
            let mut words = vec![i2c::write(true, a, false)];
            words.extend(written.iter().map(|&b| i2c::write(false, b, false)));
            words.push(i2c::write(true, a | 1, false));
            words.extend((0..answers.len()).map(|i| i2c::read(i + 1 == answers.len(), i + 1 == answers.len())));
            for &word in &words {
                h.feed(0, &[word], |_| {});
                h.ticks(1500);
                h.read(Reg::rxf(0));
            }
            h.ticks(500);
            let got = Sigrok::decode(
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
            h.set_external(move |chip, _| {
                let level = bus(chip);
                chip.drive(0, level);
            });
            h.load_into(0b01, &tx);
            h.load_into(0b10, &rx);
            h.configure(0, &tx, SmSetup { clkdiv: 4, pins: Pins { out_base: 8, set_base: 8, in_base: 8, ..Pins::default() } });
            h.configure(1, &rx, SmSetup { clkdiv: 4, pins: Pins { out_base: 9, set_base: 9, in_base: 8, ..Pins::default() } });
            h.exec(0, instr!(set(pins, 1)));
            h.exec(1, instr!(set(pins, 1)));
            h.ticks(20);
            h.enable(0b11);
            let line = h.capture(vec![Probe::new(bus)]);
            for (id, data) in &frames {
                let bits = CanFrame { id: *id, data: data.clone() }.to_bits();
                h.write(Reg::txf(0), bits.len() as u32 - 1);
                for chunk in bits.chunks(32) {
                    h.write(Reg::txf(0), chunk.iter().enumerate().fold(0, |w, (i, &b)| w | u32::from(b) << (31 - i)));
                }
                h.ticks(50 * (bits.len() * 5 / 4 + 45));
                h.drain(1, &mut Vec::new());
                h.drain(0, &mut Vec::new());
            }
            let got = Sigrok::decode(&format!("blind_can_{k}"), &line.borrow(), 50_000_000, "can:can_rx=0", "can=id:dlc:data:ack-slot:warning");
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
            let bus: Probe = Probe::new(|chip| chip.uo_out & 0b10 != 0 || chip.uo_out & 1 == 1);
            let line = h.capture(vec![bus]);
            h.ticks(300);
            h.set_quad(true);
            h.enable(1);
            h.write_burst(Reg::txf(0), &flexray::frame(flexray::CHANNEL_A, header, &payload));
            h.ticks(6 * (10 * (payload.len() + 8) + 30) + 300);
            let got = Sigrok::decode(&format!("blind_flexray_{k}"), &line.borrow(), 60_000_000, "flexray:channel=0:channel_type=A:bitrate=10000000", "flexray=fields:warnings");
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
            let lines = h.capture(vec![Probe::output(0), Probe::output(2)]);
            h.enable(0b11);
            for (sm, f) in [(0, &request[..]), (1, &response)] {
                h.feed(sm, &modbus::words(f), |_| {});
                h.ticks(16 * 11 * 16 + 1000);
            }
            let got = Sigrok::decode(&format!("blind_modbus_{k}"), &lines.borrow(), 307_200, "uart:tx=0:rx=1:baudrate=19200:parity=even,modbus", "modbus");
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
