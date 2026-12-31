//! Protocols whose programs were written for the decoders sigrok has.

use crate::bench::*;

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
    Harness::with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 3)));
        let lines = h.capture(vec![Probe::output(0), Probe::output(1)]);
        h.enable(1);
        h.ticks(50);
        for f in &frames {
            h.feed(0, f, |_| {});
            h.ticks(f[0] as usize * 12 + 400);
        }
        h.ticks(2000);
        let got = Sigrok::decode("maple_bus", &lines.borrow(), 12_000_000, "maple_bus:sdcka=0:sdckb=1", "maple_bus=fields:warnings");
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
        let marks = Sigrok::decode("maple_bus_marks", &lines.borrow(), 12_000_000, "maple_bus:sdcka=0:sdckb=1", "maple_bus=bits");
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
    Harness::with_chip(|mut h| {
        h.load(&link);
        h.configure(0, &link, SmSetup { clkdiv: 2, pins: Pins { side_base: 8, out_base: 9, in_base: 8, ..Pins::default() } });
        // The codec: SYNC read as BIT_CLK falls; the bit after SYNC is
        // first seen high starts a frame, driven from the next rising edge.
        let (mut clk, mut sync_seen, mut pos) = (false, [false; 2], None::<usize>);
        h.set_external(move |chip, _| {
            let c = chip.output(0);
            if clk && !c {
                sync_seen = [sync_seen[1], chip.output(2)];
                if sync_seen == [false, true] {
                    pos = Some(0);
                }
            }
            if !clk && c {
                if let Some(k) = pos {
                    chip.drive(0, codec_bits.get(k).copied().unwrap_or(false));
                    pos = Some(k + 1);
                }
            }
            clk = c;
        });
        let lines = h.capture(vec![Probe::output(0), Probe::output(2), Probe::output(1), Probe::input(0)]);
        let words = ac97::frames(&[request, write, request]);
        h.enable(1);
        let mut rx = Vec::new();
        h.feed(0, &words, |h| h.drain(0, &mut rx));
        h.ticks(400);
        h.drain(0, &mut rx);
        let out = Sigrok::decode("ac97", &lines.borrow(), 73_728_000, "ac97:sync=1:clk=0:out=2:in=3", "ac97=slots-out:errors:warnings");
        assert_eq!(
            out,
            [
                "READY: 1", "VALID: c00", "CODEC: 0", "READ", "ADDR: 26", "DATA:    0",
                "READY: 1", "VALID: f00", "CODEC: 0", "WRITE", "ADDR:  2", "DATA:  808", "12345", "fedcb",
                "READY: 1", "VALID: c00", "CODEC: 0", "READ", "ADDR: 26", "DATA:    0",
            ]
        );
        // The codec's frames, as sigrok reads SDATA_IN and as the chip did.
        let codec = Sigrok::decode("ac97_in", &lines.borrow(), 73_728_000, "ac97:sync=1:clk=0:out=2:in=3", "ac97=slots-in");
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
    Harness::with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, out_base: 9, set_base: 13, ..Pins::default() } });
        let lines = h.capture(vec![Probe::output(0), Probe::output(5), Probe::output(4), Probe::output(3), Probe::output(2), Probe::output(1)]);
        h.enable(1);
        for a in addresses {
            h.write(Reg::txf(0), a);
        }
        h.ticks(4 * 12 * 8 + 200);
        let got = Sigrok::decode("aud", &lines.borrow(), 60_000_000, "aud:audck=0:naudsync=1:audata3=2:audata2=3:audata1=4:audata0=5", "aud");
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
        Harness::with_chip(|mut h| {
            h.load(&tx);
            h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { set_base: 8, ..Pins::default() } });
            let line = h.capture(vec![Probe::output(0)]);
            h.enable(1);
            h.feed(0, &words, |_| {});
            h.ticks(2 * 128 * 14 + 2000);
            let bits = Sigrok::decode(name, &line.borrow(), 40_000, &format!("rc_encode:data=0:linecoding={coding}"), "rc_encode=bits");
            let words = Sigrok::decode(&format!("{name}_words"), &line.borrow(), 40_000, &format!("rc_encode:data=0:linecoding={coding}"), "rc_encode=code-words");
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
    Harness::with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 49, pins: Pins { side_base: 8, out_base: 9, ..Pins::default() } });
        let lines = h.capture(vec![Probe::output(0), Probe::output(1)]);
        h.enable(1);
        h.feed(0, &segments, |_| {});
        h.ticks(50 * (3 * 1000 + 4 * 500 + 5 * 200 + 500));
        let speeds = Sigrok::decode("stepper", &lines.borrow(), 50_000_000, "stepper_motor:step=0:dir=1", "stepper_motor=speeds");
        let positions = Sigrok::decode("stepper_pos", &lines.borrow(), 50_000_000, "stepper_motor:step=0:dir=1", "stepper_motor=positions");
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
    Harness::with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, out_base: 10, set_base: 11, ..Pins::default() } });
        let lines = h.capture(vec![Probe::output(1), Probe::output(0), Probe::output(2), Probe::output(3)]);
        h.enable(1);
        h.feed(0, &bytes, |_| {});
        h.ticks(400);
        let fields = Sigrok::decode("st7735", &lines.borrow(), 60_000_000, "st7735:cs=0:clk=1:mosi=2:dc=3", "st7735=fields");
        assert_eq!(fields, bytes.iter().map(|b| format!("{:02X}", b & 0xFF)).collect::<Vec<_>>());
        // Commands told from data by D/C: each command is named once its
        // parameters are in (the last one has none to wait for).
        let names = Sigrok::decode("st7735_desc", &lines.borrow(), 60_000_000, "st7735:cs=0:clk=1:mosi=2:dc=3", "st7735=descriptions");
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
    Harness::with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        h.ticks(100);
        for f in &frames {
            h.feed(0, &nfc::frame(f), |_| {});
            h.ticks(f.len() * 24 + 300);
        }
        let got = Sigrok::decode("iso14443a", &line.borrow(), 2_544_000, "miller:data=0:baudrate=106000", "miller=bitstrings");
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
        Harness::with_chip(|mut h| {
            h.load(&tx);
            h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
            if idle_high {
                h.exec(0, instr!(set(pins, 1)));
            }
            let line = h.capture(vec![Probe::output(0)]);
            h.enable(1);
            for l in levels {
                h.write(Reg::txf(0), u32::from(l) << 24);
            }
            h.ticks(5 * 2 * 16 * 12 + 400);
            let got = Sigrok::decode(&format!("dsi_{polarity}"), &line.borrow(), 19_200, &format!("dsi:dsi=0:polarity={polarity}"), "dsi=raw-vals");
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
    Harness::with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 7, pins: Pins { out_base: 8, set_base: 9, in_base: 8, ..Pins::default() } });
        // The listener: holds DATA while busy, releases it 20 us after
        // the talker releases CLK, answers EOI after 200 us without CLK,
        // reads a bit when CLK is released and accepts each byte.
        #[derive(Clone, Copy, PartialEq)]
        enum St { Idle, Busy, Ready(u32), Eoi(u32), Bits(u8, u8), Ack(u32) }
        let (mut st, mut timer, mut pull, mut eoi, mut clk_was) = (St::Idle, 0u32, false, false, true);
        let log = received.clone();
        h.set_external(move |chip, _| {
            let atn = !chip.output(0);
            let clk = !chip.output(1);
            let data = !(chip.output(2) || pull);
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
            let data = !(chip.output(2) || pull);
            chip.drive(0, data);
        });
        let line = |n: u8| -> Probe { Probe::new(move |chip| !chip.output(n)) };
        let lines = h.capture(vec![Probe::new(move |chip: &Chip<'_>| chip.ui_in >> 3 & 1 == 1), line(1), line(0)]);
        h.enable(1);
        h.feed(0, &words, |_| {});
        h.ticks(300_000);
        let got = Sigrok::decode("iec", &lines.borrow(), 4_000_000, "ieee488:dio1=0:clk=1:atn=2:iec_periph=yes", "ieee488=gpib:eois:texts:periphs:warnings");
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
