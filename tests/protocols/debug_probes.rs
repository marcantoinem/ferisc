//! Debug probes: the programs of this family in
//! [docs/programs.md](../../docs/programs.md), on the whole chip.

use crate::common::*;

/// The 16 states of a JTAG TAP controller (IEEE 1149.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tap {
    Reset,
    Idle,
    SelectDr,
    CaptureDr,
    ShiftDr,
    Exit1Dr,
    PauseDr,
    Exit2Dr,
    UpdateDr,
    SelectIr,
    CaptureIr,
    ShiftIr,
    Exit1Ir,
    PauseIr,
    Exit2Ir,
    UpdateIr,
}

impl Tap {
    fn next(self, tms: bool) -> Tap {
        use Tap::*;
        match (self, tms) {
            (Reset, true) => Reset,
            (Reset, false) | (Idle, false) | (UpdateDr, false) | (UpdateIr, false) => Idle,
            (Idle, true) | (UpdateDr, true) | (UpdateIr, true) => SelectDr,
            (SelectDr, false) => CaptureDr,
            (SelectDr, true) => SelectIr,
            (CaptureDr, false) | (ShiftDr, false) | (Exit2Dr, false) => ShiftDr,
            (CaptureDr, true) | (ShiftDr, true) => Exit1Dr,
            (Exit1Dr, false) | (PauseDr, false) => PauseDr,
            (Exit1Dr, true) | (Exit2Dr, true) => UpdateDr,
            (PauseDr, true) => Exit2Dr,
            (SelectIr, false) => CaptureIr,
            (SelectIr, true) => Reset,
            (CaptureIr, false) | (ShiftIr, false) | (Exit2Ir, false) => ShiftIr,
            (CaptureIr, true) | (ShiftIr, true) => Exit1Ir,
            (Exit1Ir, false) | (PauseIr, false) => PauseIr,
            (Exit1Ir, true) | (Exit2Ir, true) => UpdateIr,
            (PauseIr, true) => Exit2Ir,
        }
    }
}

#[test]
fn jtag_idcode_and_user_register() -> TestResult {
    use ferisc::programs::jtag;
    const IDCODE: u32 = 0x4BA0_0477;
    const IR_IDCODE: u32 = 0b1110;
    const IR_USER: u32 = 0b1000;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;

    // A device with a 4-bit IR, IDCODE, BYPASS and an 8-bit user register.
    // TDI GPIO 8, TMS 9, TCK 10, TDO input GPIO 11.
    let (mut state, mut ir, mut dr, mut instruction, mut user) =
        (Tap::Reset, 0u32, 0u32, IR_IDCODE, 0x5Cu32);
    let (mut tck, mut tdo) = (false, true);
    h.set_external(move |chip, _| {
        let (tdi, tms, clock) = (
            chip.uo_out & 1 == 1,
            chip.uo_out & 2 != 0,
            chip.uo_out & 4 != 0,
        );
        let dr_len = match instruction {
            IR_IDCODE => 32,
            IR_USER => 8,
            _ => 1,
        };
        if clock && !tck {
            match state {
                Tap::CaptureDr => {
                    dr = match instruction {
                        IR_IDCODE => IDCODE,
                        IR_USER => user,
                        _ => 0,
                    }
                }
                Tap::ShiftDr => dr = dr >> 1 | u32::from(tdi) << (dr_len - 1),
                Tap::CaptureIr => ir = 0b0001,
                Tap::ShiftIr => ir = ir >> 1 | u32::from(tdi) << 3,
                _ => {}
            }
            state = state.next(tms);
            match state {
                Tap::Reset => instruction = IR_IDCODE,
                Tap::UpdateIr => instruction = ir,
                Tap::UpdateDr if instruction == IR_USER => user = dr,
                _ => {}
            }
        } else if !clock && tck {
            tdo = match state {
                Tap::ShiftDr => dr & 1 == 1,
                Tap::ShiftIr => ir & 1 == 1,
                _ => true,
            };
        }
        tck = clock;
        chip.ui_in = (chip.ui_in & !0b100_0000) | u8::from(tdo) << 6;
    });

    let program = jtag::probe(2, 2);
    h.load(&program);
    h.configure(
        0,
        &program,
        SmSetup {
            clkdiv: 1,
            pins: Pins {
                out_base: 8,
                side_base: 10,
                in_base: 11,
                ..Pins::default()
            },
        },
    );
    h.enable(1);
    let scan = |h: &mut Harness<'_>, pairs: &[(bool, bool)]| {
        for word in jtag::pack(pairs) {
            queue(h, 0, word);
        }
        let words: Vec<u32> = (0..pairs.len() / 32 + 1).map(|_| receive(h, 0)).collect();
        jtag::unpack(&words, pairs.len())
    };
    let tms = |bits: &[u8]| bits.iter().map(|&b| (b == 1, false)).collect::<Vec<_>>();
    // `n` shift cycles of `value`, TMS high on the last one.
    let shift = |value: u32, n: usize| {
        (0..n)
            .map(|i| (i == n - 1, value >> i & 1 == 1))
            .collect::<Vec<_>>()
    };

    // Test-Logic-Reset, then the IDCODE that reset selects.
    let pairs = [
        tms(&[1, 1, 1, 1, 1, 0, 1, 0, 0]),
        shift(0, 32),
        tms(&[1, 0]),
    ]
    .concat();
    let tdo = scan(&mut h, &pairs);
    assert_eq!(
        tdo[9..41],
        BitOrder::MsbFirst.to_word_bits(IDCODE.reverse_bits(), 32)[..],
        "IDCODE, least significant bit first"
    );

    // IR = USER: the capture pattern 0001 comes out.
    let pairs = [tms(&[1, 1, 0, 0]), shift(IR_USER, 4), tms(&[1, 0])].concat();
    let tdo = scan(&mut h, &pairs);
    assert_eq!(tdo[4..8], [true, false, false, false]);

    // Write the user register twice: each scan returns the previous value.
    for (write, previous) in [(0xA5u32, 0x5Cu32), (0x3C, 0xA5)] {
        let pairs = [tms(&[1, 0, 0]), shift(write, 8), tms(&[1, 0])].concat();
        let tdo = scan(&mut h, &pairs);
        let read = tdo[3..11]
            .iter()
            .rev()
            .fold(0u32, |v, &b| v << 1 | u32::from(b));
        assert_eq!(read, previous);
    }

    // A long scan: 40 cycles span two TDO words.
    let pairs = [tms(&[1, 1, 1, 1, 1, 0, 1, 0, 0]), shift(0xFFFF_FFFF, 31)].concat();
    let tdo = scan(&mut h, &pairs);
    assert_eq!(tdo[9..40], BitOrder::MsbFirst.to_word_bits(IDCODE.reverse_bits(), 32)[..31]);
    Ok(())
}

#[test]
fn swd_dp_reads_and_writes() -> TestResult {
    use ferisc::programs::swd;
    const IDCODE: u32 = 0x2BA0_1477;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;

    // A SW-DP on SWDIO = GPIO 0 (pulled up), SWCLK = GPIO 8.
    #[derive(Debug, Clone, Copy)]
    enum Phase {
        Idle,
        Request(u32, u32),
        Read(u32, u32),
        Write(u32, u8, u32),
    }
    let (mut phase, mut ones, mut reset_seen) = (Phase::Idle, 0u32, false);
    let (mut clock, mut drive) = (false, None::<bool>);
    let mut ctrl_stat = 0u32;
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let notes = log.clone();
    h.set_external(move |chip, _| {
        let host = chip.uio_oe & 1 == 1;
        assert!(!(host && drive.is_some()), "SWDIO driven by both sides");
        let level = if host {
            chip.uio_out & 1 == 1
        } else {
            drive.unwrap_or(true)
        };
        let swclk = chip.uo_out & 1 == 1;
        if swclk && !clock {
            ones = if host && level { ones + 1 } else { 0 };
            if ones >= 50 {
                reset_seen = true;
                phase = Phase::Idle;
                drive = None;
            }
            phase = match phase {
                Phase::Idle if reset_seen && host && level => Phase::Request(1, 1),
                Phase::Idle => Phase::Idle,
                Phase::Request(bits, n) => {
                    let bits = bits | u32::from(level) << n;
                    if n + 1 < 8 {
                        Phase::Request(bits, n + 1)
                    } else {
                        let parity = (bits >> 1 & 0xF).count_ones() & 1;
                        let ok = bits & 1 == 1
                            && bits >> 6 & 1 == 0
                            && bits >> 7 & 1 == 1
                            && parity == bits >> 5 & 1;
                        notes
                            .borrow_mut()
                            .push(format!("request {bits:02x} ok {ok}"));
                        if !ok {
                            Phase::Idle
                        } else if bits >> 2 & 1 == 1 {
                            Phase::Read(bits, 0)
                        } else {
                            Phase::Write(bits, 0, 0)
                        }
                    }
                }
                Phase::Read(request, e) => {
                    let e = e + 1;
                    let address = request >> 3 & 3;
                    let value = match address {
                        0 => IDCODE,
                        1 => ctrl_stat,
                        _ => 0,
                    };
                    drive = match e {
                        1 => Some(true), // ACK OK: 1, 0, 0
                        2 | 3 => Some(false),
                        4..=35 => Some(value >> (e - 4) & 1 == 1),
                        36 => Some(value.count_ones() & 1 == 1),
                        _ => None,
                    };
                    if e >= 37 {
                        Phase::Idle
                    } else {
                        Phase::Read(request, e)
                    }
                }
                Phase::Write(request, e, data) => {
                    let e = e + 1;
                    drive = match e {
                        1 => Some(true),
                        2 | 3 => Some(false),
                        _ => None,
                    };
                    let data = if (6..=37).contains(&e) {
                        data | u32::from(level) << (e - 6)
                    } else {
                        data
                    };
                    if e == 38 {
                        let parity_ok = data.count_ones() & 1 == u32::from(level);
                        notes.borrow_mut().push(format!(
                            "write {:x} = {data:08x} parity {parity_ok}",
                            request >> 3 & 3
                        ));
                        if parity_ok && request >> 3 & 3 == 1 {
                            ctrl_stat = data;
                        }
                        Phase::Idle
                    } else {
                        Phase::Write(request, e, data)
                    }
                }
            };
        }
        clock = swclk;
        chip.uio_in = (chip.uio_in & !1) | u8::from(level);
    });

    let program = swd::probe(2, 2);
    h.load(&program);
    h.configure(
        1,
        &program,
        SmSetup {
            clkdiv: 1,
            pins: Pins {
                out_base: 0,
                set_base: 0,
                in_base: 0,
                side_base: 8,
                ..Pins::default()
            },
        },
    );
    h.exec(1, instr!(set(pins, 0)));
    // SWCLK and SWDIO, also decoded by sigrok (common.rs).
    let lines = capture(&mut h, vec![output(0), line(0)]);
    h.enable(0b10);

    let write = |h: &mut Harness<'_>, bits: u8, data: u32| {
        queue(h, 1, swd::write(bits));
        queue(h, 1, data);
    };
    let read = |h: &mut Harness<'_>, bits: u8| {
        queue(h, 1, swd::read(bits));
        swd::sampled(receive(h, 1), bits)
    };
    // Line reset, JTAG-to-SWD, line reset, idle cycles.
    write(&mut h, 32, u32::MAX);
    write(&mut h, 32, u32::MAX);
    write(&mut h, 16, 0xE79E);
    write(&mut h, 32, u32::MAX);
    write(&mut h, 32, u32::MAX);
    write(&mut h, 8, 0);
    let transaction = |h: &mut Harness<'_>, address: u8, data: Option<u32>| -> (u32, Option<u32>) {
        write(h, 8, swd::request(false, data.is_none(), address));
        read(h, 1); // turnaround
        let ack = read(h, 3);
        match data {
            None => {
                let value = read(h, 32);
                let parity = read(h, 1);
                read(h, 1); // turnaround
                assert_eq!(parity, value.count_ones() & 1, "read parity");
                (ack, Some(value))
            }
            Some(value) => {
                read(h, 1); // turnaround
                write(h, 32, value);
                write(h, 1, value.count_ones() & 1);
                (ack, None)
            }
        }
    };
    assert_eq!(
        transaction(&mut h, 0x0, None),
        (0b001, Some(IDCODE)),
        "{:?}",
        log.borrow()
    );
    assert_eq!(transaction(&mut h, 0x4, Some(0x5000_0000)), (0b001, None));
    write(&mut h, 8, 0);
    assert_eq!(
        transaction(&mut h, 0x4, None),
        (0b001, Some(0x5000_0000)),
        "{:?}",
        log.borrow()
    );
    assert_eq!(transaction(&mut h, 0x0, None), (0b001, Some(IDCODE)));
    h.ticks(100);
    let got = sigrok("swd", &lines.borrow(), 1_000_000, "swd:swclk=0:swdio=1", "swd");
    // The decoder follows the line resets, the switch from JTAG, and each
    // request, acknowledge and data word (it checks the parities).
    let expected = [
        "LINERESET", "JTAG->SWD", "LINERESET",
        "IDCODE", "OK", "0x2ba01477",
        "W CTRL/STAT", "OK", "0x50000000",
        "R CTRL/STAT", "OK", "0x50000000",
        "IDCODE", "OK", "0x2ba01477",
    ];
    assert_eq!(got, expected);
    Ok(())
}
