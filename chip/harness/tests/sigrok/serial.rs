//! Serial links and fieldbuses.

use crate::bench::*;

#[test]
fn uart() -> TestResult {
    use programs::uart;
    let text = b"ferisc, decoded by sigrok";
    let (tx, rx) = (uart::tx(8), uart::rx(8, 4));
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        // 2 clocks a step, 8 steps a bit: 115,200 baud is 1,843,200 samples/s.
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        h.loop_back();
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(0b11);
        let words: Vec<u32> = text.iter().map(|&b| u32::from(b)).collect();
        h.feed(0, &words, |_| {});
        h.ticks(9 * 160 + 400);
        let got = Sigrok::decode("uart", &line.borrow(), 1_843_200, "uart:rx=0:baudrate=115200", "uart=rx-data");
        assert_eq!(got, hex(text));
    })
}

#[test]
fn dmx512() -> TestResult {
    use programs::dmx512;
    let tx = dmx512::tx();
    let packets = [[0u32, 255, 128, 1, 0x42], [0, 1, 2, 3, 4]];
    Harness::with_chip(|mut h| {
        h.load(&tx);
        // 2 clocks a step instead of 1 us.
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        for p in packets {
            let words: Vec<u32> = std::iter::once(4).chain(p).collect();
            h.feed(0, &words, |_| {});
            h.ticks(2 * 1300);
        }
        // 2 MHz: 1 us steps, 250 kbaud 8N2 with the break and mark after it.
        let decoders = "uart:rx=0:baudrate=250000:stop_bits=2,dmx512:format=hex:show_zero=yes";
        let got = Sigrok::decode("dmx512", &line.borrow(), 2_000_000, decoders, "dmx512=startcode:chan_data:break:error");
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
    Harness::with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        let words: Vec<u32> = bytes.iter().map(|&b| u32::from(b)).collect();
        h.feed(0, &words, |_| {});
        h.ticks(10 * 16 * 8 + 400);
        // 16 clocks a bit: 31,250 baud is 500,000 samples/s.
        let got = Sigrok::decode("midi", &line.borrow(), 500_000, "uart:rx=0:baudrate=31250,midi", "midi=text-verbose");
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
    Harness::with_chip(|mut h| {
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
            h.ticks(16 * 11 * 10 + 1000);
        }
        // 16 clocks a bit: 19,200 baud 8E1 is 307,200 samples/s.
        let got = Sigrok::decode("modbus", &lines.borrow(), 307_200, "uart:tx=0:rx=1:baudrate=19200:parity=even,modbus", "modbus");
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
    Harness::with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        let words: Vec<u32> = frame.iter().map(|&b| sbus::word(b)).collect();
        h.feed(0, &words, |_| {});
        h.ticks(20 * 12 * 8 + 400);
        // 20 clocks a bit: 100,000 baud 8E2 (inverted) is 2 Msamples/s.
        let got = Sigrok::decode(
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
fn lin() -> TestResult {
    use programs::lin;
    let tx = lin::tx(8);
    let data = [0x01u8, 0x80, 0xFF];
    Harness::with_chip(|mut h| {
        h.load(&tx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        let words: Vec<u32> = lin::header(0x10).into_iter().chain(lin::response(0x10, &data)).collect();
        h.feed(0, &words, |_| {});
        h.ticks(8 * 16 * 10 + 400);
        // 16 clocks a bit: 19,200 baud is 307,200 samples/s.
        let got = Sigrok::decode("lin", &line.borrow(), 307_200, "uart:rx=0:baudrate=19200,lin", "lin");
        let check = lin::checksum(lin::pid(0x10), &data, true);
        assert_eq!(
            got,
            ["Break condition", "Sync", "ID: 10 Parity: 1 (ok)", "Data: 0x01", "Data: 0x80", "Data: 0xFF", &format!("Checksum: 0x{check:02X}")]
        );
    })
}
