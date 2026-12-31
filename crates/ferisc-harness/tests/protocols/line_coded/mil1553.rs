//! MIL-STD-1553.

use crate::bench::*;

/// MIL-STD-1553 half bits of a word: `true` positive, `false` negative.
fn mil1553_halves(command: bool, data: u16) -> Vec<bool> {
    let mut halves = if command {
        vec![true, true, true, false, false, false]
    } else {
        vec![false, false, false, true, true, true]
    };
    let parity = data.count_ones().is_multiple_of(2); // odd parity
    for bit in (0..16).rev().map(|i| data >> i & 1 == 1).chain([parity]) {
        halves.extend([bit, !bit]); // a one is positive then negative
    }
    halves
}

/// 1 Mbit/s: a half bit is 30 clocks, 10 steps of 3.
const MIL1553_HALF: usize = 30;

/// The bus seen through a 1553 receiver chip: (positive, negative)
/// outputs from the driver's TX- and TX+ inputs.
fn mil1553_bus(pair: u8) -> u8 {
    match pair {
        0b10 => 0b01, // positive
        0b01 => 0b10, // negative
        _ => 0b00,
    }
}

#[test]
fn mil1553_transmitter_follows_the_standard() -> TestResult {
    use ferisc::programs::mil1553;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    let tx = mil1553::tx(10);
    h.load_into(0b0001, &tx);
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
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    h.set_monitor(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 3)
    });
    h.enable(0b0001);
    h.ticks(50);
    // A bus controller to terminal 5, subaddress 1, two words, then later a
    // status word alone.
    let message = [
        (true, mil1553::command(5, false, 1, 2)),
        (false, 0x1234),
        (false, 0xFFFE),
    ];
    h.write_burst(Reg::txf(0), &message.map(|(c, d)| mil1553::word(c, d)));
    h.ticks(140 * MIL1553_HALF);
    h.write(Reg::txf(0), mil1553::word(true, 5 << 11));
    h.ticks(50 * MIL1553_HALF);
    let samples = samples.borrow();
    let mut cursor = 0;
    for (n, words) in [&message[..], &[(true, 5u16 << 11)][..]]
        .into_iter()
        .enumerate()
    {
        let halves: Vec<bool> = words
            .iter()
            .flat_map(|&(c, d)| mil1553_halves(c, d))
            .collect();
        let first = cursor
            + samples[cursor..]
                .iter()
                .position(|&s| s != 0)
                .expect("a message");
        for (i, &positive) in halves.iter().enumerate() {
            let at = first + i * MIL1553_HALF;
            let want = if positive {
                mil1553::POSITIVE
            } else {
                mil1553::NEGATIVE
            };
            assert!(
                samples[at..at + MIL1553_HALF].iter().all(|&s| s == want),
                "message {n}: half bit {i}: {:?} want {want}",
                &samples[at - 2..at + MIL1553_HALF + 2]
            );
        }
        let end = first + halves.len() * MIL1553_HALF;
        assert!(
            samples[end..end + 4 * MIL1553_HALF]
                .iter()
                .all(|&s| s == mil1553::IDLE),
            "message {n}: idle after it: {:?}",
            &samples[end - 2..end + 40]
        );
        cursor = end;
    }
    Ok(())
}

#[test]
fn mil1553_receiver_on_a_generated_bus() -> TestResult {
    use ferisc::programs::mil1553;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    let rx = mil1553::rx(10);
    h.load_into(0b0010, &rx);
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
    // A command, two data words, a gap; a status word whose parity is
    // wrong; then a message from a transmitter 1 % slow.
    let mut line: Vec<u8> = vec![0; 2000];
    let push = |words: &[(bool, u16)], half: usize, bad_parity: bool, line: &mut Vec<u8>| {
        let mut halves: Vec<bool> = words
            .iter()
            .flat_map(|&(c, d)| mil1553_halves(c, d))
            .collect();
        if bad_parity {
            let n = halves.len();
            halves[n - 2] = !halves[n - 2];
            halves[n - 1] = !halves[n - 1];
        }
        for positive in halves {
            line.extend(std::iter::repeat_n(
                if positive { 0b01 } else { 0b10 },
                half,
            ));
        }
        line.extend([0u8; 300]);
    };
    let first = [
        (true, mil1553::command(3, false, 2, 2)),
        (false, 0xA55A),
        (false, 0x0001),
    ];
    push(&first, MIL1553_HALF, false, &mut line);
    push(&[(true, 3 << 11)], MIL1553_HALF, true, &mut line);
    let slow = [(true, mil1553::command(7, true, 4, 1)), (false, 0x7FFF)];
    push(&slow, 30, false, &mut line);
    // 1 % slow: one clock more every 100.
    let n = line.len();
    let (head, tail) = line.split_at(n - (40 * 31 + 300));
    let mut stretched = head.to_vec();
    for (i, &level) in tail.iter().enumerate() {
        stretched.push(level);
        if i % 100 == 99 {
            stretched.push(level);
        }
    }
    let origin = h.cycle();
    h.set_external(move |chip, cycle| {
        let level = stretched
            .get((cycle - origin) as usize)
            .copied()
            .unwrap_or(0);
        chip.ui_in = (chip.ui_in & !0b1_1000) | level << 3;
    });
    h.enable(0b0010);
    let mut got = Vec::new();
    for _ in 0..6 {
        got.push(mil1553::decode(h.receive(1)));
    }
    let ok = |command, data| mil1553::Word {
        command,
        data,
        parity_ok: true,
    };
    let mut expected: Vec<_> = first.iter().map(|&(c, d)| ok(c, d)).collect();
    expected.push(mil1553::Word {
        command: true,
        data: 3 << 11,
        parity_ok: false,
    });
    expected.extend(slow.iter().map(|&(c, d)| ok(c, d)));
    assert_eq!(got, expected);
    Ok(())
}

/// Both redundant buses at once, all four state machines: a transmitter
/// and a receiver on bus A (GPIO 8 and 9 out, 8 and 9 in) and on bus B
/// (GPIO 10 and 11), each bus looped back through a transceiver model.
#[test]
fn mil1553_dual_redundant_buses() -> TestResult {
    use ferisc::programs::mil1553;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    let (tx, rx) = (mil1553::tx(10), mil1553::rx(10));
    h.load_into(0b0101, &tx);
    h.load_into(0b1010, &rx);
    for (bus, base) in [(0u8, 8u8), (1, 10)] {
        h.configure(
            2 * bus,
            &tx,
            SmSetup {
                clkdiv: 2,
                pins: Pins {
                    out_base: base,
                    set_base: base,
                    ..Pins::default()
                },
            },
        );
        h.configure(
            2 * bus + 1,
            &rx,
            SmSetup {
                clkdiv: 2,
                pins: Pins {
                    in_base: base,
                    jmp_pin: base,
                    ..Pins::default()
                },
            },
        );
    }
    h.set_external(|chip, _| {
        let a = mil1553_bus(chip.uo_out & 3);
        let b = mil1553_bus(chip.uo_out >> 2 & 3);
        chip.ui_in = (chip.ui_in & 0b1000_0111) | a << 3 | b << 5;
    });
    h.enable(0b1111);
    h.ticks(100);
    // Different messages on the two buses, sent at the same time: a
    // receive command with three data words on A, a command and one data
    // word on B.
    let on_a = [
        (true, mil1553::command(1, false, 3, 3)),
        (false, 0xDEAD),
        (false, 0xBEEF),
        (false, 0x0000),
    ];
    let on_b = [(true, mil1553::command(2, true, 9, 1)), (false, 0x8001)];
    let words = |m: &[(bool, u16)]| {
        m.iter()
            .map(|&(c, d)| mil1553::word(c, d))
            .collect::<Vec<_>>()
    };
    h.write_burst(Reg::txf(0), &words(&on_a));
    h.write_burst(Reg::txf(2), &words(&on_b));
    for (sm, message) in [(1u8, &on_a[..]), (3, &on_b[..])] {
        let got: Vec<_> = (0..message.len())
            .map(|_| mil1553::decode(h.receive(sm)))
            .collect();
        let expected: Vec<_> = message
            .iter()
            .map(|&(command, data)| mil1553::Word {
                command,
                data,
                parity_ok: true,
            })
            .collect();
        assert_eq!(got, expected, "bus {}", if sm == 1 { 'A' } else { 'B' });
    }
    assert_eq!(h.read(Reg::IRQ), 0, "no Manchester error");
    Ok(())
}
