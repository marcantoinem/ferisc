//! Car buses: CAN, CAN FD and FlexRay.

use crate::bench::*;

fn pack_msb(bits: &[bool]) -> Vec<u32> {
    bits.chunks(32)
        .map(|chunk| {
            chunk
                .iter()
                .enumerate()
                .fold(0u32, |word, (i, &bit)| word | u32::from(bit) << (31 - i))
        })
        .collect()
}

/// Bits as the receiver returns them: 32 per word, the last word right-aligned.
fn received_words(bits: &[bool]) -> Vec<u32> {
    let mut words = pack_msb(bits);
    let last = words.len() - 1;
    words[last] >>= 32 - bits.len() % 32;
    words
}

/// 5 clocks per step and 10 steps per bit: 1 Mbit/s from a 50 MHz clock.
const CAN_BIT: usize = 50;

struct CanBus<'a> {
    h: Harness<'a>,
    /// Bus level at every clock.
    trace: Rc<RefCell<Vec<bool>>>,
    /// Clock at which the bus is forced to the opposite level for one bit.
    glitch: Rc<RefCell<Option<u64>>>,
}

impl CanBus<'_> {
    fn queue(&mut self, frame: &[bool]) {
        self.h.write(Reg::txf(0), frame.len() as u32 - 1);
        for word in pack_msb(frame) {
            self.h.write(Reg::txf(0), word);
        }
    }

    /// Words the receiver holds, and the transmitter's acknowledge word.
    fn collect(&mut self, words: usize) -> (Vec<u32>, u32) {
        let got = (0..words).map(|_| self.h.read(Reg::rxf(1))).collect();
        (got, self.h.read(Reg::rxf(0)))
    }
}

/// Transmitter on state machine 0 (TX pin GPIO 8), receiver on state machine
/// 1 (TX pin GPIO 9); both read the bus on input GPIO 8. The bus is the
/// wired AND of the two TX pins, as with two transceivers.
fn can_bus<'a>(chip: Chip<'a>) -> CanBus<'a> {
    let (tx, rx) = (programs::can::tx(), programs::can::rx(1));
    let mut h = Harness::new(chip);
    let trace = Rc::new(RefCell::new(Vec::new()));
    let glitch = Rc::new(RefCell::new(None::<u64>));
    let (sink, fault) = (trace.clone(), glitch.clone());
    h.set_external(move |chip, cycle| {
        let mut bus = chip.uo_out & 0b11 == 0b11;
        if let Some(at) = *fault.borrow()
            && cycle >= at
            && cycle < at + CAN_BIT as u64
        {
            bus = !bus;
        }
        sink.borrow_mut().push(bus);
        chip.ui_in = (chip.ui_in & !0b1000) | (u8::from(bus) << 3);
    });

    h.load_into(0b01, &tx);
    h.configure(
        0,
        &tx,
        SmSetup {
            clkdiv: 4,
            pins: Pins {
                out_base: 8,
                set_base: 8,
                in_base: 8,
                ..Pins::default()
            },
        },
    );
    h.load_into(0b10, &rx);
    h.configure(
        1,
        &rx,
        SmSetup {
            clkdiv: 4,
            pins: Pins {
                out_base: 9,
                set_base: 9,
                in_base: 8,
                ..Pins::default()
            },
        },
    );

    // Both TX pins recessive.
    h.exec(0, instr!(set(pins, 1)));
    h.exec(1, instr!(set(pins, 1)));
    h.ticks(20);
    trace.borrow_mut().clear();
    h.enable(0b11);
    CanBus { h, trace, glitch }
}

/// Levels of the bus, one per bit, from the first falling edge at or after
/// clock `from`; also returns the clock of that edge.
fn bus_bits(trace: &[bool], from: usize, count: usize) -> (Vec<bool>, usize) {
    let start = from
        + trace[from..]
            .windows(2)
            .position(|w| w[0] && !w[1])
            .expect("a start of frame")
        + 1;
    let bits = (0..count)
        .map(|i| trace[start + i * CAN_BIT + CAN_BIT / 2])
        .collect();
    (bits, start)
}

#[test]
fn can_frames_loop_back_with_acknowledge() -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&Chip::model_config())?;
    let mut bus = can_bus(chip);

    let frames = [
        CanFrame { id: 0x123, data: vec![0xDE, 0xAD, 0xBE, 0xEF, 0x00, 0x00, 0xFF, 0xFF] }.to_bits(),
        CanFrame { id: 0x7FF, data: vec![] }.to_bits(),
        CanFrame { id: 0x000, data: vec![0x00, 0x1F] }.to_bits(),
    ];
    let mut from = 0;
    for (number, frame) in frames.iter().enumerate() {
        bus.queue(frame);
        bus.h.ticks(CAN_BIT * (frame.len() * 5 / 4 + 45));
        let stream = [
            frame.clone(),
            BitOrder::MsbFirst.to_word_bits(Crc::CAN.remainder(frame), 15),
        ]
        .concat();
        let (words, ack) = bus.collect(stream.len().div_ceil(32));
        assert_eq!(
            words,
            received_words(&stream),
            "frame {number}: received bits"
        );
        assert_eq!(ack, 0, "frame {number}: acknowledged");
        assert_eq!(
            bus.h.read(Reg::IRQ),
            0,
            "frame {number}: no CRC or stuff error"
        );

        // On the bus: the stuffed frame, CRC delimiter, ACK slot driven by
        // the receiver, then ACK delimiter, end of frame and intermission.
        let mut line = LineCode::CAN.encode(&stream, true);
        line.extend([true, false]);
        line.extend([true; 11]);
        let trace = bus.trace.borrow();
        let (bits, start) = bus_bits(&trace, from, line.len());
        assert_eq!(bits, line, "frame {number}: bus levels");
        // Every edge of the stuffed part falls on a bit boundary.
        let stuffed = line.len() - 13;
        for clock in start..start + stuffed * CAN_BIT {
            if trace[clock] != trace[clock - 1] {
                assert_eq!(
                    (clock - start) % CAN_BIT,
                    0,
                    "frame {number}: edge off the bit grid"
                );
            }
        }
        from = start + line.len() * CAN_BIT - CAN_BIT;
    }
    Ok(())
}

#[test]
fn can_receiver_rejects_a_corrupted_frame() -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&Chip::model_config())?;
    let mut bus = can_bus(chip);

    let frame = CanFrame { id: 0x2A5, data: vec![0x11, 0x22, 0x33] }.to_bits();
    let stream = [
        frame.clone(),
        BitOrder::MsbFirst.to_word_bits(Crc::CAN.remainder(&frame), 15),
    ]
    .concat();
    let line = LineCode::CAN.encode(&stream, true);
    // Flip one level in the data field, where it changes neither the length
    // code nor the stuffing, so only the CRC can catch it.
    let flipped = (25..line.len() - 20)
        .find(|&i| {
            let mut bad = line.clone();
            bad[i] = !bad[i];
            matches!(LineCode::CAN.decode(&bad, stream.len(), true), Ok((_, used)) if used == line.len())
        })
        .expect("a level that can flip");

    bus.queue(&frame);
    // Find the start of frame, then schedule the fault. The frame may have
    // started while the host was still queueing its last word.
    let sof = |trace: &[bool]| trace.windows(2).position(|w| w[0] && !w[1]);
    while sof(&bus.trace.borrow()).is_none() {
        bus.h.tick();
    }
    let start = {
        let trace = bus.trace.borrow();
        bus.h.cycle() - trace.len() as u64 + sof(&trace).expect("a start of frame") as u64 + 1
    };
    assert!(
        start + (flipped * CAN_BIT) as u64 > bus.h.cycle(),
        "the fault is still ahead"
    );
    *bus.glitch.borrow_mut() = Some(start + (flipped * CAN_BIT) as u64);
    bus.h.ticks(CAN_BIT * (line.len() + 45));
    let (_, ack) = bus.collect(stream.len().div_ceil(32));
    assert_eq!(ack, 1, "nobody acknowledged");
    assert_eq!(
        bus.h.read(Reg::IRQ),
        1 << 1,
        "CRC error flag, no stuff error"
    );
    bus.h.write(Reg::IRQ, 1 << 1);

    // The node recovers: the next frame goes through.
    *bus.glitch.borrow_mut() = None;
    let frame = CanFrame { id: 0x055, data: vec![0x99] }.to_bits();
    let stream = [
        frame.clone(),
        BitOrder::MsbFirst.to_word_bits(Crc::CAN.remainder(&frame), 15),
    ]
    .concat();
    bus.queue(&frame);
    bus.h.ticks(CAN_BIT * (stream.len() * 5 / 4 + 45));
    let (words, ack) = bus.collect(stream.len().div_ceil(32));
    assert_eq!(words, received_words(&stream));
    assert_eq!(ack, 0);
    assert_eq!(bus.h.read(Reg::IRQ), 0);
    Ok(())
}

#[test]
fn flexray_frames_at_10_mbit() -> TestResult {
    use ferisc::programs::flexray;
    // 10 Mbit/s: 6 steps of one clock per bit. TxD on GPIO 8, TxEN on
    // GPIO 9; the transceiver model drives RxD (input GPIO 8) with TxD
    // while TxEN is low, and keeps it high (idle) otherwise.
    let (tx, rx) = (flexray::tx(6, 8), flexray::rx(6));
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    h.load_into(0b01, &tx);
    h.load_into(0b10, &rx);
    h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
    h.configure(1, &rx, SmSetup { clkdiv: 0, pins: Pins { in_base: 8, jmp_pin: 8, ..Pins::default() } });
    h.exec(0, instr!(set(pins, 3)));
    // Armed, the model inverts one data bit of the next frame: bit 3 of
    // the second payload byte, 74 bits after the start of its TSS.
    let corrupt = Rc::new(RefCell::new((false, None::<u64>)));
    let flip = corrupt.clone();
    h.set_external(move |chip, cycle| {
        let enabled = chip.uo_out & 0b10 == 0;
        let mut level = !enabled || chip.uo_out & 1 == 1;
        let mut flip = flip.borrow_mut();
        if flip.0 && flip.1.is_none() && enabled {
            flip.1 = Some(cycle + 6 * 74);
        }
        if flip.1.is_some_and(|at| (at..at + 6).contains(&cycle)) {
            level = !level;
        }
        chip.drive(0, level);
    });
    let line = h.record(|chip| chip.uo_out & 0b10 != 0 || chip.uo_out & 1 == 1);
    let rxd = h.capture(vec![Probe::input(0)]);
    h.write(Reg::txf(1), flexray::CHANNEL_A);
    h.set_quad(true);
    h.enable(0b11);
    // A static frame of 8 payload bytes from a sync node, and one of 16.
    let frames: [(u16, bool, &[u8]); 3] = [
        (12, true, &[0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88]),
        (300, false, &[0xFF; 16]),
        (5, false, &[0x00, 0x01]),
    ];
    for (index, &(id, sync, payload)) in frames.iter().enumerate() {
        let header = flexray::header(id, sync, false, (payload.len() / 2) as u8, index as u8);
        let words = flexray::frame(flexray::CHANNEL_A, header, payload);
        let from = line.borrow().len();
        if index == 2 {
            // The last frame gets a bit inverted in its payload.
            corrupt.borrow_mut().0 = true;
        }
        h.write_burst(Reg::txf(0), &words[..words.len().min(8)]);
        if words.len() > 8 {
            h.write_burst(Reg::txf(0), &words[8..]);
        }
        let bytes: Vec<u8> = header.iter().chain(payload).copied().collect();
        let crc = flexray::frame_crc(flexray::CHANNEL_A, &bytes);
        let mut expected = bytes.clone();
        expected.extend(&crc.to_be_bytes()[1..]);
        let first = h.receive(1);
        let mut got = vec![first];
        while got.len() < flexray::words_of(first) {
            got.push(h.receive(1));
        }
        if index == 2 {
            assert_eq!(flexray::decode(&got), None, "frame CRC error found");
            continue;
        }
        assert_eq!(flexray::decode(&got).as_deref(), Some(&expected[..]), "frame {index}");
        // On the line: TSS 8 bits, FSS, BSS + 8 bits per byte, FES.
        h.ticks(100);
        let samples = line.borrow()[from..].to_vec();
        let start = samples.iter().position(|&s| !s).unwrap();
        let mut bits = vec![false; 8];
        bits.push(true);
        for &b in &expected {
            bits.extend([true, false]);
            bits.extend((0..8).rev().map(|i| b >> i & 1 == 1));
        }
        bits.extend([false, true]);
        for (k, &bit) in bits.iter().enumerate() {
            let window = &samples[start + 6 * k..start + 6 * k + 6];
            assert!(window.iter().all(|&s| s == bit), "frame {index}, bit {k}: {window:?}");
        }
    }
    h.ticks(300);
    // sigrok reads the RxD the receiver saw: both CRCs good on the first
    // two frames, the frame CRC bad on the third.
    let got = Sigrok::decode("flexray_rx", &rxd.borrow(), 60_000_000, "flexray:channel=0:channel_type=A:bitrate=10000000", "flexray=fields:warnings");
    let verdicts: Vec<String> = got
        .iter()
        .filter(|l| l.starts_with("Frame ID") || l.contains("CRC"))
        .map(|l| l.split_once(" 0x").map_or(l.clone(), |(field, rest)| format!("{field} {}", rest.split_once(' ').map_or("", |x| x.1))))
        .collect();
    assert_eq!(
        verdicts,
        ["Frame ID: 12", "Header CRC: (OK)", "Frame CRC: (OK)", "Frame ID: 300", "Header CRC: (OK)", "Frame CRC: (OK)", "Frame ID: 5", "Header CRC: (OK)", "Frame CRC: (bad)"],
        "sigrok: {got:?}"
    );
    Ok(())
}

#[test]
fn can_fd_frames_with_both_crcs() -> TestResult {
    use ferisc::programs::can_fd;
    // 1 Mbit/s: 20 steps of 3 clocks per bit. Transmitter SM0 (TX GPIO 8),
    // receiver SM1, CRC-17 checker SM2 (ACK on GPIO 9), CRC-21 checker SM3
    // (ACK on GPIO 10). The bus (input GPIO 8) is the AND of the three
    // pins, as with three transceivers.
    const BIT: usize = 60;
    let tx = can_fd::tx(20);
    let rx = can_fd::rx(20, 0);
    let (c17, c21) = (can_fd::checker(20, false, 0), can_fd::checker(20, true, 0));
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    h.load_into(0b0001, &tx);
    h.load_into(0b0010, &rx);
    h.load_into(0b0100, &c17);
    h.load_into(0b1000, &c21);
    let pins = |out: u8| Pins { out_base: out, set_base: out, in_base: 8, jmp_pin: 8, ..Pins::default() };
    h.configure(0, &tx, SmSetup { clkdiv: 2, pins: pins(8) });
    h.configure(1, &rx, SmSetup { clkdiv: 2, pins: pins(11) });
    h.configure(2, &c17, SmSetup { clkdiv: 2, pins: pins(9) });
    h.configure(3, &c21, SmSetup { clkdiv: 2, pins: pins(10) });
    for sm in [0, 2, 3] {
        h.exec(sm, instr!(set(pins, 1)));
    }
    h.exec(1, can_fd::rx_start(&rx));
    h.set_external(|chip, _| {
        let bus = chip.uo_out & 0b111 == 0b111;
        chip.drive(0, bus);
    });
    let line = h.record(|chip| chip.uo_out & 0b111 == 0b111);
    h.ticks(20);
    h.enable(0b1111);
    h.ticks(12 * BIT); // the receiver waits for an idle bus

    let frames: Vec<(u16, Vec<u8>, bool)> = vec![
        (0x123, vec![0xDE, 0xAD, 0xBE, 0xEF, 0x00, 0x00, 0xFF], false),
        (0x7EF, vec![], true),
        (0x000, (0..8).collect(), false),
        (0x555, vec![0xFF; 12], false),
        (0x0F0, (0..16).map(|i| i * 17).collect(), false),
        (0x3C3, (0..20).map(|i| !i).collect(), true),
        (0x2AA, vec![0x00; 24], false),
        (0x101, (0..32).map(|i| i * 7).collect(), false),
        (0x7AF, (0..48).map(|i| i ^ 0x5A).collect(), false),
        (0x001, (0..64).map(|i| 255 - i).collect(), true),
        (0x400, (0..64u8).map(|i| i.wrapping_mul(37).wrapping_add(1)).collect(), false),
    ];
    let mut fifos: [Vec<u32>; 4] = Default::default();
    let drain = |h: &mut Harness<'_>, fifos: &mut [Vec<u32>; 4]| {
        let empty = h.read(Reg::FSTAT) >> 8;
        for sm in 0..4 {
            if empty >> sm & 1 == 0 {
                fifos[sm].push(h.read(Reg::rxf(sm as u8)));
            }
        }
    };
    for (index, (id, data, esi)) in frames.iter().enumerate() {
        let bits = can_fd::frame(*id, data, *esi);
        let crc21 = data.len() > 16;
        let mut words = can_fd::words(&bits);
        if index == 3 {
            // A frame whose last CRC bit is wrong: nobody acknowledges it.
            let n = bits.len() - 1;
            words[1 + n / 32] ^= 1 << (31 - n % 32);
        }
        let from = line.borrow().len();
        h.feed(0, &words, |h| drain(h, &mut fifos));
        let rx_len = 2 + data.len() / 4;
        let mut waited = 0;
        while fifos[0].is_empty() || fifos[1].len() < rx_len || fifos[2].len() < 2 || fifos[3].len() < 2 {
            h.ticks(500);
            drain(&mut h, &mut fifos);
            waited += 1;
            assert!(waited < 2000, "frame {index}: {:?}", fifos.each_ref().map(Vec::len));
        }
        // Past the end of frame and intermission.
        h.ticks(14 * BIT);
        drain(&mut h, &mut fifos);
        let ack = fifos[0].remove(0);
        let received: Vec<u32> = fifos[1].drain(..rx_len).collect();
        let checks: Vec<[u32; 2]> = [2, 3].map(|sm| [fifos[sm].remove(0), fifos[sm].remove(0)]).to_vec();
        assert!(fifos.iter().all(Vec::is_empty), "frame {index}: extra words {fifos:?}");
        assert_eq!(can_fd::rx_words(received[0]), rx_len, "frame {index}: length");
        assert_eq!(can_fd::decode(&received), (*id, *esi, data.clone()), "frame {index}: received");
        let (own, other) = if crc21 { (checks[1], checks[0]) } else { (checks[0], checks[1]) };
        // The stuff count and CRC as received, without fixed stuff bits.
        let width = if crc21 { 21 } else { 17 };
        let groups = (width + 4usize).div_ceil(4);
        let tail: Vec<bool> = bits[bits.len() - (width + 4 + groups)..].iter().enumerate().filter(|(i, _)| i % 5 != 0).map(|(_, &b)| b).collect();
        let mut tail_word = tail.iter().fold(0u32, |w, &b| w << 1 | u32::from(b));
        if index == 3 {
            tail_word ^= 1;
            assert_ne!(own[1], 0, "frame {index}: CRC error found");
            assert_eq!(ack, 1, "frame {index}: not acknowledged");
        } else {
            assert_eq!(own[1], 0, "frame {index}: CRC remainder");
            assert_eq!(ack, 0, "frame {index}: acknowledged");
        }
        assert_eq!(own[0], tail_word, "frame {index}: stuff count and CRC");
        assert_ne!(other[1], 0, "frame {index}: the other checker finds a mismatch");
        assert_eq!(h.read(Reg::IRQ), 0, "frame {index}: no flag left, no stuff error");

        // On the bus: the frame bits, CRC delimiter, ACK slot, then
        // recessive; every edge on the bit grid.
        let trace = line.borrow();
        let start = from + trace[from..].windows(2).position(|w| w[0] && !w[1]).expect("a start of frame") + 1;
        let mut expected = bits.clone();
        if index == 3 {
            let n = expected.len() - 1;
            expected[n] = !expected[n];
        }
        expected.extend([true, index == 3, true]);
        let levels: Vec<bool> = (0..expected.len()).map(|i| trace[start + i * BIT + BIT / 2]).collect();
        assert_eq!(levels, expected, "frame {index}: bus levels");
        for clock in start..start + bits.len() * BIT {
            if trace[clock] != trace[clock - 1] {
                assert_eq!((clock - start) % BIT, 0, "frame {index}: edge off the bit grid");
            }
        }
    }
    Ok(())
}
