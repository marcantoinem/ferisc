//! Aircraft and spacecraft buses.

use crate::bench::*;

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
    Harness::with_chip(|mut h| {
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
        h.set_external(|chip, _| {
            let (positive, negative) = (chip.output(1), chip.output(0));
            chip.drive(0, positive);
            chip.drive(1, negative);
        });
        let bus = h.capture(vec![Probe::output(1)]);
        h.enable(0b11);
        h.ticks(50);
        let fifo: Vec<u32> = words.iter().map(|&(c, d)| mil1553::word(c, d)).collect();
        h.feed(0, &fifo[..4], |_| {});
        h.ticks(20 * 60 * 5);
        h.feed(0, &fifo[4..], |_| {});
        h.ticks(20 * 60 * 3);
        let mut got = Vec::new();
        h.drain(1, &mut got);
        let got: Vec<mil1553::Word> = got.into_iter().map(mil1553::decode).collect();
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
    Harness::with_chip(|mut h| {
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
        let lines = h.capture(vec![Probe::output(0), Probe::output(1)]);
        for &w in &words {
            h.write(Reg::txf(0), w);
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
    Harness::with_chip(|mut h| {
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
        let lines = h.capture(vec![Probe::output(0), Probe::output(1)]);
        h.enable(1);
        h.feed(0, &spacewire::words(&chars), |_| {});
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
