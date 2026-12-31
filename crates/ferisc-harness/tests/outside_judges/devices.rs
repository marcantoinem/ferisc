//! Devices that answer: pads, cards, converters, flash and keyboards.

use crate::bench::*;

#[test]
fn joybus() -> TestResult {
    use programs::joybus;
    let program = joybus::host();
    let pad = Rc::new(RefCell::new(JoybusPad::new(60)));
    Harness::with_chip(|mut h| {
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
        h.set_external(move |chip, cycle| pad.borrow_mut().clock(chip, cycle));
        let line = h.capture(vec![Probe::new(|chip: &Chip<'_>| chip.uio_in & 1 == 1)],
        );
        h.enable(0b01);
        for (command, bits, bytes) in [joybus::N64_INFO, joybus::N64_STATE, joybus::GAMECUBE_POLL] {
            for w in joybus::command(command, bits, bytes) {
                h.write(Reg::txf(0), w);
            }
            for _ in 0..bytes {
                h.receive(0);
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

/// A smart card on the I/O line, counting card clocks (372 an etu), as in
/// `tests/protocols/serial/` without the error signalling: it answers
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
    Harness::with_chip(|mut h| {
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
        h.set_external(move |chip, _| {
            let reader = (chip.uio_oe & 1 == 1).then_some(chip.uio_out & 1 == 1);
            let line = model.borrow_mut().clock(reader, chip.uo_out & 1 == 1);
            chip.uio_in = (chip.uio_in & !1) | u8::from(line);
        });
        let lines = h.capture(vec![Probe::output(0), Probe::new(|chip: &Chip<'_>| chip.uio_in & 1 == 1)],
        );
        h.enable(0b11);
        let etu = 744;
        let header = [0x00, 0xA4, 0x04, 0x00, 0x02].map(iso7816::send);
        h.feed(0, &header, |_| {});
        h.feed(0, &[iso7816::RECEIVE], |_| {});
        h.ticks(40 * etu);
        h.feed(0, &[0x3F, 0x00].map(iso7816::send), |_| {});
        h.feed(0, &[iso7816::RECEIVE, iso7816::RECEIVE], |_| {});
        h.ticks(100 * etu);
        let mut got = Vec::new();
        h.drain(0, &mut got);
        let got: Vec<_> = got.into_iter().map(iso7816::received).collect();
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
fn hx711() -> TestResult {
    use programs::hx711;
    let values: [i32; 4] = [123_456, -1, 8_388_607, -8_388_608];
    for pulses in [
        hx711::CHANNEL_A_128,
        hx711::CHANNEL_B_32,
        hx711::CHANNEL_A_64,
    ] {
        let program = hx711::read(pulses, 2, 2);
        Harness::with_chip(|mut h| {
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
            h.set_external(move |chip, t| {
                let now = chip.output(1);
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
                chip.drive(0, dout);
            });
            let lines = h.capture(vec![
                    Probe::new(|chip: &Chip<'_>| chip.ui_in >> 3 & 1 == 1),
                    Probe::output(1),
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
            h.drain(0, &mut read);
            let read: Vec<_> = read.into_iter().map(hx711::value).collect();
            assert_eq!(read, values, "{pulses} pulses: the program's readings");
        })?;
    }
    Ok(())
}

#[test]
fn qspi_flash_read() -> TestResult {
    use programs::qspi;
    // The flash model of tests/protocols/buses/: command and address on
    // IO0 as SCK rises, 8 dummy clocks, then nibbles put out as SCK falls.
    // IO0 to IO3 on GPIO 0 to 3, SCK GPIO 8, CS GPIO 9. DSView's QSPI
    // decoder reads the pads: command, address, dummy clocks and the bytes,
    // which must be the words the program returned. `twolinesmode=qspi`:
    // otherwise it falls back to single-line SPI for a byte time whose IO2
    // or IO3 bits are all 0 or all 1, which flash data can be.
    let program = qspi::read();
    let memory: Vec<u8> = (0..1024u32).map(|i| (i * 7 + 3) as u8).collect();
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        let (mut sck, mut rises, mut cmd, mut out) = (false, 0usize, 0u32, 0xFu8);
        let mem = memory.clone();
        h.set_external(move |chip, _| {
            let (s, cs) = (chip.output(0), chip.output(1));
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
        });
        let bus = h.capture(vec![Probe::output(0), Probe::pad(0), Probe::pad(1), Probe::pad(2), Probe::pad(3), Probe::output(1)]);
        h.enable(1);
        let mut words = Vec::new();
        for (address, count) in [(0x100u32, 3u32), (0x3FE, 1)] {
            h.write(Reg::txf(0), qspi::read_command(address));
            h.write(Reg::txf(0), count - 1);
            h.ticks(4 * (40 + 8 * count as usize * 3) + 100);
            for _ in 0..count {
                words.push(h.read(Reg::rxf(0)));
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

#[test]
fn ps2_host_to_device() -> TestResult {
    use programs::ps2;
    // The keyboard model of tests/protocols/pulse_coded/: DATA GPIO 0,
    // CLK GPIO 1, open drain, steps of 4 clocks, a keyboard clock of 160
    // clocks, except that the keyboard here starts clocking half a clock
    // period after the host releases CLK (the model there starts at once,
    // so CLK never shows the release). DSView's PS/2 decoder, which reads
    // both directions, reads the host's request to send (CLK released with
    // DATA low), the bytes on the rising edges of CLK, their parity, the
    // stop bit and the ACK.
    let program = ps2::host_tx();
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 0, out_base: 0, in_base: 0, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 3, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let (mut clk_low_since, mut requested, mut started) = (None::<u64>, false, None::<u64>);
        h.set_external(move |chip, cycle| {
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
        });
        let bus = h.capture(vec![Probe::line(1), Probe::line(0)]);
        h.enable(1);
        for b in [0xEDu8, 0x02, 0xF4] {
            h.write(Reg::txf(0), ps2::command(b));
            h.ticks(160 * 4 + 12 * 160 + 400);
        }
        let acks = [h.read(Reg::rxf(0)), h.read(Reg::rxf(0)), h.read(Reg::rxf(0))];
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
