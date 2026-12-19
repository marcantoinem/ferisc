//! Links that use the line coder (10BASE-T has its own file, `tests/ethernet.rs`): the programs of this family in
//! [docs/programs.md](../../docs/programs.md), on the whole chip.

use crate::common::*;

/// Bits of a classical CAN base data frame from start of frame to the end
/// of the data field.
fn can_frame(id: u16, data: &[u8]) -> Vec<bool> {
    let control = data.len() as u32; // RTR, IDE, r0, DLC
    [
        msb_first(u32::from(id), 12),
        msb_first(control, 7),
        bytes_msb_first(data),
    ]
    .concat()
}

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
        self.h.write(reg::txf(0), frame.len() as u32 - 1);
        for word in pack_msb(frame) {
            self.h.write(reg::txf(0), word);
        }
    }

    /// Words the receiver holds, and the transmitter's acknowledge word.
    fn collect(&mut self, words: usize) -> (Vec<u32>, u32) {
        let got = (0..words).map(|_| self.h.read(reg::rxf(1))).collect();
        (got, self.h.read(reg::rxf(0)))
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
    h.external = Some(Box::new(move |chip, cycle| {
        let mut bus = chip.uo_out & 0b11 == 0b11;
        if let Some(at) = *fault.borrow()
            && cycle >= at
            && cycle < at + CAN_BIT as u64
        {
            bus = !bus;
        }
        sink.borrow_mut().push(bus);
        chip.ui_in = (chip.ui_in & !0b1000) | (u8::from(bus) << 3);
    }));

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

fn pack_lsb(bits: &[bool]) -> Vec<u32> {
    bits.chunks(32)
        .map(|chunk| {
            chunk
                .iter()
                .enumerate()
                .fold(0u32, |word, (i, &bit)| word | u32::from(bit) << i)
        })
        .collect()
}

/// Checks that `samples` holds each of `symbols` for exactly `period` clocks.
fn assert_symbols(samples: &[u8], symbols: &[u8], period: usize, what: &str) {
    for (index, &symbol) in symbols.iter().enumerate() {
        let window = &samples[index * period..(index + 1) * period];
        assert!(
            window.iter().all(|&s| s == symbol),
            "{what}: symbol {index} of {} should be {symbol:02b}, got {window:?}",
            symbols.len()
        );
    }
}

/// Reads a packet of `len` bytes (from the PID on) from `usb::rx` on state
/// machine `sm`: its data words, then the count word `n`, one to three bits
/// over the packet (the end of packet; three only at full speed).
fn usb_packet(h: &mut Harness<'_>, sm: u8, len: usize) -> Vec<u8> {
    let bits = 8 * len;
    let mut words: Vec<u32> = Vec::new();
    let n = loop {
        // The count word comes after (bits + extra) / 32 + 1 data words.
        let word = receive(h, sm);
        if words.len() >= (bits + 1) / 32 + 1 && words.len() == (word as usize) / 32 + 1 {
            assert!((bits + 1..=bits + 3).contains(&(word as usize)), "{word} bits for {len} bytes");
            break word as usize;
        }
        assert!(words.len() <= (bits + 3) / 32 + 1, "no count word for {len} bytes: {words:x?}");
        words.push(word);
    };
    words.push(n as u32);
    ferisc::programs::usb::packet(&words)
}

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

/// Bits of `words`, first at the top.
fn word_bits(words: &[u32]) -> Vec<bool> {
    words.iter().flat_map(|&w| (0..32).rev().map(move |i| w >> i & 1 == 1)).collect()
}

/// Bits of a biphase mark coded line sampled every clock, `half` clocks a
/// half bit: a 1 when a bit has a transition in its middle.
fn bmc_bits(samples: &[bool], half: usize) -> Vec<bool> {
    let r = runs(samples);
    let mut bits = Vec::new();
    let mut i = 1; // the leading idle low run
    while i < r.len() {
        // A long run is a 0 or the trailing half cell, then idle: a
        // spurious 0 after a packet does not matter.
        let one = r[i].1 < half * 3 / 2;
        bits.push(one);
        i += if one { 2 } else { 1 };
    }
    bits
}

#[test]
fn can_frames_loop_back_with_acknowledge() -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    let mut bus = can_bus(chip);

    let frames = [
        can_frame(0x123, &[0xDE, 0xAD, 0xBE, 0xEF, 0x00, 0x00, 0xFF, 0xFF]),
        can_frame(0x7FF, &[]),
        can_frame(0x000, &[0x00, 0x1F]),
    ];
    let mut from = 0;
    for (number, frame) in frames.iter().enumerate() {
        bus.queue(frame);
        bus.h.ticks(CAN_BIT * (frame.len() * 5 / 4 + 45));
        let stream = [
            frame.clone(),
            msb_first(u32::from(crc(15, 0x4599, 0, frame)), 15),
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
            bus.h.read(reg::IRQ),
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
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    let mut bus = can_bus(chip);

    let frame = can_frame(0x2A5, &[0x11, 0x22, 0x33]);
    let stream = [
        frame.clone(),
        msb_first(u32::from(crc(15, 0x4599, 0, &frame)), 15),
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
        bus.h.cycle - trace.len() as u64 + sof(&trace).expect("a start of frame") as u64 + 1
    };
    assert!(
        start + (flipped * CAN_BIT) as u64 > bus.h.cycle,
        "the fault is still ahead"
    );
    *bus.glitch.borrow_mut() = Some(start + (flipped * CAN_BIT) as u64);
    bus.h.ticks(CAN_BIT * (line.len() + 45));
    let (_, ack) = bus.collect(stream.len().div_ceil(32));
    assert_eq!(ack, 1, "nobody acknowledged");
    assert_eq!(
        bus.h.read(reg::IRQ),
        1 << 1,
        "CRC error flag, no stuff error"
    );
    bus.h.write(reg::IRQ, 1 << 1);

    // The node recovers: the next frame goes through.
    *bus.glitch.borrow_mut() = None;
    let frame = can_frame(0x055, &[0x99]);
    let stream = [
        frame.clone(),
        msb_first(u32::from(crc(15, 0x4599, 0, &frame)), 15),
    ]
    .concat();
    bus.queue(&frame);
    bus.h.ticks(CAN_BIT * (stream.len() * 5 / 4 + 45));
    let (words, ack) = bus.collect(stream.len().div_ceil(32));
    assert_eq!(words, received_words(&stream));
    assert_eq!(ack, 0);
    assert_eq!(bus.h.read(reg::IRQ), 0);
    Ok(())
}

#[test]
fn hdlc_frames() -> TestResult {
    let program = programs::hdlc::tx();
    let samples = Rc::new(RefCell::new(Vec::new()));
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    let mut h = Harness::new(chip);
    // 25 clocks per step, 4 steps per bit: 500 kbit/s, slow enough for the
    // host to queue the payload while the opening flag goes out.
    let period = 100;
    h.load(&program);
    h.configure(
        2,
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
    h.exec(2, instr!(set(pins, 1)));
    h.ticks(60);
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 1)
    }));
    h.enable(0b100);

    let payloads: [&[u8]; 3] = [b"123456789", &[0xFF, 0xFF, 0x7E, 0x00, 0xF8], &[0x3F]];
    let mut from = 0;
    for payload in payloads {
        let data = lsb_first(payload);
        h.write(reg::txf(2), data.len() as u32 - 1);
        for word in pack_lsb(&data) {
            h.write(reg::txf(2), word);
        }
        h.ticks(period * (data.len() * 6 / 5 + 50));
        let check = !crc(16, 0x1021, 0xFFFF, &data);
        let stream = [data, msb_first(u32::from(check), 16)].concat();
        let flag = [false, true, true, true, true, true, true, false];
        let line = [
            &flag[..],
            &LineCode::HDLC.encode(&stream, false),
            &flag[..],
            &[true; 4][..],
        ]
        .concat();
        let symbols: Vec<u8> = line.iter().map(|&level| u8::from(level)).collect();
        let samples = samples.borrow();
        let start = from
            + samples[from..]
                .iter()
                .position(|&s| s == 0)
                .expect("a flag");
        assert_symbols(
            &samples[start..],
            &symbols,
            period,
            &format!("payload {payload:02x?}"),
        );
        from = start + symbols.len() * period;
    }
    Ok(())
}

#[test]
fn usb_low_speed_loopback() -> TestResult {
    use ferisc::programs::usb;
    use ferisc_test::usb_host::UsbHost;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    // The transmitter on SM0 drives D- GPIO 8 and D+ GPIO 9 (outputs only,
    // so always on); the pads loop back to the inputs GPIO 8 and 9, where
    // the receiver (SM1) and the transmitter's end of packet detector
    // listen. 3 clocks per step, 11 steps per bit.
    let (link, rx) = (usb::half_duplex(11, 3, 5), usb::rx(11, 5));
    h.load_into(0b01, &link);
    h.load_into(0b10, &rx);
    let pins = Pins {
        out_base: 8,
        set_base: 8,
        in_base: 8,
        ..Pins::default()
    };
    h.configure(0, &link, SmSetup { clkdiv: 2, pins });
    h.configure(1, &rx, SmSetup { clkdiv: 2, pins });
    h.exec(0, instr!(set(pins, 1))); // idle J
    h.external = Some(Box::new(|chip, _| {
        chip.ui_in = (chip.ui_in & !0b1_1000) | (chip.uo_out & 0b11) << 3
    }));
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 3)
    }));
    h.ticks(10);
    h.enable(0b11);
    // Data packets (long runs of ones take stuff bits), a token, a
    // handshake and an empty data packet.
    let payloads: [&[u8]; 3] = [
        &[0x80, 0x06, 0x00, 0x01, 0x00, 0x00, 0x12, 0x00],
        &[0xFF, 0xFF, 0xFF, 0xFD, 0x00, 0x7E],
        &[0x3F],
    ];
    let mut packets: Vec<Vec<u8>> = Vec::new();
    for (pid, payload) in [0xC3u8, 0x4B, 0xC3].into_iter().zip(payloads) {
        let check = (!crc(16, 0x8005, 0xFFFF, &lsb_first(payload)))
            .reverse_bits()
            .to_le_bytes();
        assert_eq!(usb::crc16(payload), check, "the host's CRC");
        packets.push([&[pid][..], payload, &check].concat());
    }
    packets.push(vec![0x69, 0x00, 0x10]);
    packets.push(vec![0xD2]);
    packets.push([&[0x4B][..], &usb::crc16(&[])].concat());
    let line = UsbHost::new(33, 0);
    for packet in &packets {
        let from = samples.borrow().len();
        for word in usb::frame(packet) {
            queue(&mut h, 0, word);
        }
        // The receiver's words: the packet, then one or two bits of the end
        // of packet.
        let bits = 8 * packet.len();
        let mut words: Vec<u32> = (0..(bits + 2) / 32 + 1)
            .map(|_| receive(&mut h, 1))
            .collect();
        let n = receive(&mut h, 1) as usize;
        assert!(n == bits + 1 || n == bits + 2, "{packet:02x?}: {n} bits");
        words.push(n as u32);
        assert_eq!(&usb::packet(&words), packet, "received");
        // The pair: SYNC, NRZI with stuff bits, the end of packet.
        h.ticks(33 * 4);
        assert_eq!(
            &line.decode(&samples.borrow()[from..]),
            packet,
            "on the pair"
        );
        assert_eq!(
            h.read(reg::IRQ),
            0,
            "the receiver took the end of packet flag"
        );
    }
    Ok(())
}

#[test]
fn usb_low_speed_device_on_two_state_machines() -> TestResult {
    // 1.5 Mbit/s at 60 MHz: 40 clocks per bit, 10 steps of 4 clocks. D- on
    // GPIO 0, D+ on GPIO 1 (the line idles at J with D- high).
    usb_device_control_read(10, 3)
}

#[test]
fn usb_full_speed_device_on_two_state_machines() -> TestResult {
    // 12 Mbit/s at 60 MHz: 5 clocks per bit, 5 steps of 1 clock. The same
    // programs with the pair the other way round: D+ on GPIO 0, D- on
    // GPIO 1 (a full-speed line idles at J with D+ high).
    usb_device_control_read(5, 0)
}

/// A control read between the host model and a device on SM2 (`usb::rx`)
/// and SM3 (`usb::half_duplex`, the 4-word FIFO), `bit_steps` steps of
/// `clkdiv + 1` clocks per bit, the pair on GPIO 0 and 1 (J's high line
/// first).
fn usb_device_control_read(bit_steps: u8, clkdiv: u16) -> TestResult {
    use ferisc::programs::usb;
    use ferisc_test::usb_host::UsbHost;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let (rx, link) = (usb::rx(bit_steps, 2), usb::half_duplex(bit_steps, if bit_steps > 5 { 3 } else { 1 }, 2));
    h.load_into(0b0100, &rx);
    h.load_into(0b1000, &link);
    let pins = Pins {
        in_base: 0,
        out_base: 0,
        set_base: 0,
        ..Pins::default()
    };
    h.configure(2, &rx, SmSetup { clkdiv, pins });
    h.configure(3, &link, SmSetup { clkdiv, pins });
    let clocks = usize::from(bit_steps) * (usize::from(clkdiv) + 1);
    h.set_quad(true);
    let host = Rc::new(RefCell::new(UsbHost::new(clocks, 0)));
    let model = host.clone();
    h.external = Some(Box::new(move |chip, _| model.borrow_mut().clock(chip)));
    h.ticks(10);
    h.enable(0b1100);

    // The CRC helper against the reference model.
    let payload = [0x12, 0x01, 0x10, 0x01, 0x00, 0x00, 0x00, 0x08];
    let check = (!crc(16, 0x8005, 0xFFFF, &lsb_first(&payload)))
        .reverse_bits()
        .to_le_bytes();
    assert_eq!(usb::crc16(&payload), check);

    let wait_host = |h: &mut Harness<'_>| {
        while !host.borrow().idle() {
            h.ticks(400);
        }
    };
    // A control read, as at enumeration: SETUP token, DATA0, the device's
    // ACK; IN token, the device's DATA1, the host's ACK; then an OUT token
    // and an empty DATA1 for the status stage, ACK.
    let setup = [0x80, 0x06, 0x00, 0x01, 0x00, 0x00, 0x40, 0x00];
    let data0: Vec<u8> = [&[0xC3][..], &setup, &usb::crc16(&setup)].concat();
    let data1: Vec<u8> = [&[0x4B][..], &payload, &usb::crc16(&payload)].concat();
    let empty: Vec<u8> = [&[0x4B][..], &usb::crc16(&[])].concat();
    let script: [(&[u8], Option<&[u8]>); 6] = [
        (&[0x2D, 0x00, 0x10], None),         // SETUP to address 0, endpoint 0
        (&data0, Some(&[0xD2])),             // DATA0, the device ACKs
        (&[0x69, 0x00, 0x10], Some(&data1)), // IN, the device answers DATA1
        (&[0xD2], None),                     // the host ACKs
        (&[0xE1, 0x00, 0x10], None),         // OUT
        (&empty, Some(&[0xD2])),             // empty DATA1, ACK
    ];
    let mut device_packets = 0;
    for (index, (packet, answer)) in script.into_iter().enumerate() {
        host.borrow_mut().send(packet);
        wait_host(&mut h);
        assert_eq!(
            usb_packet(&mut h, 2, packet.len()),
            packet,
            "packet {index}: what the device received"
        );
        if let Some(answer) = answer {
            // One quad burst: at full speed a word lasts 160 clocks.
            h.write_burst(reg::txf(3), &usb::frame(answer));
            // The device sends it, then lets the pair go.
            let mut tries = 0;
            while host.borrow().sent.len() == device_packets || h.chip.uio_oe & 0b11 != 0 {
                h.ticks(400);
                tries += 1;
                assert!(tries < 1000, "packet {index}: no answer");
            }
            let sent = host.borrow().decode(&host.borrow().sent[device_packets]);
            assert_eq!(
                sent, answer,
                "packet {index}: the device's answer on the pair"
            );
            device_packets += 1;
            // The receiver saw it too; the host drops it.
            assert_eq!(
                usb_packet(&mut h, 2, answer.len()),
                answer,
                "packet {index}: the device's own packet"
            );
        }
    }
    assert_eq!(host.borrow().collisions, 0);
    assert_eq!(
        h.read(reg::IRQ) & 1 << 2,
        0,
        "the receiver took every end of packet"
    );
    assert_eq!(
        h.read(reg::FSTAT) >> 8 & 0b1100,
        0b1100,
        "nothing left in the RX FIFOs"
    );
    Ok(())
}

#[test]
fn mil1553_transmitter_follows_the_standard() -> TestResult {
    use ferisc::programs::mil1553;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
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
    h.monitor = Some(Box::new(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 3)
    }));
    h.enable(0b0001);
    h.ticks(50);
    // A bus controller to terminal 5, subaddress 1, two words, then later a
    // status word alone.
    let message = [
        (true, mil1553::command(5, false, 1, 2)),
        (false, 0x1234),
        (false, 0xFFFE),
    ];
    h.write_burst(reg::txf(0), &message.map(|(c, d)| mil1553::word(c, d)));
    h.ticks(140 * MIL1553_HALF);
    h.write(reg::txf(0), mil1553::word(true, 5 << 11));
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
    let mut h = new_chip(&runtime)?;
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
    let origin = h.cycle;
    h.external = Some(Box::new(move |chip, cycle| {
        let level = stretched
            .get((cycle - origin) as usize)
            .copied()
            .unwrap_or(0);
        chip.ui_in = (chip.ui_in & !0b1_1000) | level << 3;
    }));
    h.enable(0b0010);
    let mut got = Vec::new();
    for _ in 0..6 {
        got.push(mil1553::decode(receive(&mut h, 1)));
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
    let mut h = new_chip(&runtime)?;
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
    h.external = Some(Box::new(|chip, _| {
        let a = mil1553_bus(chip.uo_out & 3);
        let b = mil1553_bus(chip.uo_out >> 2 & 3);
        chip.ui_in = (chip.ui_in & 0b1000_0111) | a << 3 | b << 5;
    }));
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
    h.write_burst(reg::txf(0), &words(&on_a));
    h.write_burst(reg::txf(2), &words(&on_b));
    for (sm, message) in [(1u8, &on_a[..]), (3, &on_b[..])] {
        let got: Vec<_> = (0..message.len())
            .map(|_| mil1553::decode(receive(&mut h, sm)))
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
    assert_eq!(h.read(reg::IRQ), 0, "no Manchester error");
    Ok(())
}

#[test]
fn manchester_stream() -> TestResult {
    use programs::manchester;
    // TX on SM0 and RX on SM1, half bits of 8 steps, the TX 3 % slow.
    let (tx, rx) = (manchester::tx(8), manchester::rx(8));
    let data = [0x5555_5555u32, 0xD391_A5C3, 0x0000_0000, 0xFFFF_FFFF, 0x1234_5678];
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, ..Pins::default() } });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins: Pins { in_base: 8, jmp_pin: 8, ..Pins::default() } });
        // The transmitter 3 % slow: 2.0625 clocks a step.
        h.set_clkdiv(0, 1, 16);
        h.external = Some(Box::new(|chip, _| {
            let level = out_pin(chip, 0);
            drive(chip, 0, level);
        }));
        for &w in &data[..4] {
            h.write(reg::txf(0), w);
        }
        h.enable(0b11);
        h.write(reg::txf(0), data[4]);
        let mut got = Vec::new();
        for _ in 0..8 {
            h.ticks(600);
            while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                got.push(h.read(reg::rxf(1)));
            }
        }
        // The payload after the 0101... preamble, as sent.
        let rx_bits = word_bits(&got);
        let payload = word_bits(&data[1..]);
        let found = rx_bits.windows(payload.len()).any(|w| w == &payload[..]);
        assert!(found, "payload not found in {got:08x?}");
    })
}

#[test]
fn usb_pd_messages() -> TestResult {
    use programs::{bmc, spdif, usb_pd};
    use usb_pd::{Packet, Sop};
    assert_eq!(usb_pd::crc32(b"123456789"), 0xCBF4_3926, "CRC-32 check value");
    let caps = [usb_pd::fixed_pdo(5000, 3000), usb_pd::fixed_pdo(9000, 3000)];
    assert_eq!(caps[0], 0x0001_912C);
    let source_caps = usb_pd::header(usb_pd::SOURCE_CAPABILITIES, 2, 0, true, true);
    let good_crc = usb_pd::header(usb_pd::GOOD_CRC, 0, 0, false, false);
    let request = usb_pd::header(usb_pd::REQUEST, 1, 1, false, false);
    let mut words = usb_pd::encode(Sop::Sop, source_caps, &caps);
    words.extend(usb_pd::encode(Sop::Sop, good_crc, &[]));
    words.extend(usb_pd::encode(Sop::SopPrime, request, &[usb_pd::request(2, 2000, 3000)]));
    words.extend(bmc::encode(&usb_pd::hard_reset_bits()));
    // Preambles to push the last bits out of the receiver.
    words.extend(bmc::encode(&[false; 64]));
    let (tx, rx) = (spdif::tx(), bmc::rx(8));
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        // Half bits of 8 clocks: 3.75 Mbit/s instead of 300 kbit/s.
        let pins = Pins { out_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 7, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 0, pins });
        loopback(&mut h);
        let line = record(&mut h, |chip| out_pin(chip, 0));
        let cc = capture(&mut h, vec![input(0)]);
        feed(&mut h, 0, &words[..8], |_| {});
        h.enable(0b11);
        let mut got = Vec::new();
        feed(&mut h, 0, &words[8..], |h| drain(h, 1, &mut got));
        for _ in 0..10 {
            h.ticks(200);
            drain(&mut h, 1, &mut got);
        }
        // sigrok closes a packet after 1 ms of idle (4,800 samples).
        h.ticks(5000);
        // The CC line the receiver saw, at 4.8 Msamples/s: 300 kbit/s for
        // sigrok. The trailing preambles have no start of packet.
        let got_sigrok = sigrok("bmc_rx", &cc.borrow(), 4_800_000, "usb_power_delivery:cc1=0:fulltext=yes", "usb_power_delivery=text:warning");
        let packets: Vec<&str> = got_sigrok.iter().take(4).map(|l| l.split_once("): ").map_or(l.as_str(), |x| x.1)).collect();
        assert_eq!(
            packets,
            [
                "(r3) SRC[0]: SOURCE CAP - [1] [Fixed] 5V 3A (15W) - [2] [Fixed] 9V 3A (27W)",
                "(r3) SNK[0]: GOOD CRC",
                "(r3) SNK[1]: REQUEST - [1] (PDO #2: Fixed 9V) 2A (operating) / 3A (max)",
                "HRST",
            ],
            "sigrok: {got_sigrok:?}"
        );
        let expected = [
            Packet::Message { sop: Sop::Sop, header: source_caps, objects: caps.to_vec() },
            Packet::Message { sop: Sop::Sop, header: good_crc, objects: vec![] },
            Packet::Message { sop: Sop::SopPrime, header: request, objects: vec![usb_pd::request(2, 2000, 3000)] },
            Packet::HardReset,
        ];
        assert_eq!(usb_pd::decode(&bmc::bits(&got)), expected, "bmc::rx");
        assert_eq!(usb_pd::decode(&bmc_bits(&line.borrow(), 8)), expected, "the line");
        // A flipped bit fails the CRC.
        let mut bits = usb_pd::packet_bits(Sop::Sop, source_caps, &caps);
        bits[64 + 20 + 30] ^= true;
        assert_eq!(usb_pd::decode(&bits), [Packet::Bad(Sop::Sop)]);
    })
}

#[test]
fn flexray_frames_at_10_mbit() -> TestResult {
    use ferisc::programs::flexray;
    // 10 Mbit/s: 6 steps of one clock per bit. TxD on GPIO 8, TxEN on
    // GPIO 9; the transceiver model drives RxD (input GPIO 8) with TxD
    // while TxEN is low, and keeps it high (idle) otherwise.
    let (tx, rx) = (flexray::tx(6, 8), flexray::rx(6));
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    h.load_into(0b01, &tx);
    h.load_into(0b10, &rx);
    h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
    h.configure(1, &rx, SmSetup { clkdiv: 0, pins: Pins { in_base: 8, jmp_pin: 8, ..Pins::default() } });
    h.exec(0, instr!(set(pins, 3)));
    // Armed, the model inverts one data bit of the next frame: bit 3 of
    // the second payload byte, 74 bits after the start of its TSS.
    let corrupt = Rc::new(RefCell::new((false, None::<u64>)));
    let flip = corrupt.clone();
    h.external = Some(Box::new(move |chip, cycle| {
        let enabled = chip.uo_out & 0b10 == 0;
        let mut level = !enabled || chip.uo_out & 1 == 1;
        let mut flip = flip.borrow_mut();
        if flip.0 && flip.1.is_none() && enabled {
            flip.1 = Some(cycle + 6 * 74);
        }
        if flip.1.is_some_and(|at| (at..at + 6).contains(&cycle)) {
            level = !level;
        }
        drive(chip, 0, level);
    }));
    let line = record(&mut h, |chip| chip.uo_out & 0b10 != 0 || chip.uo_out & 1 == 1);
    let rxd = capture(&mut h, vec![input(0)]);
    h.write(reg::txf(1), flexray::CHANNEL_A);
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
        h.write_burst(reg::txf(0), &words[..words.len().min(8)]);
        if words.len() > 8 {
            h.write_burst(reg::txf(0), &words[8..]);
        }
        let bytes: Vec<u8> = header.iter().chain(payload).copied().collect();
        let crc = flexray::frame_crc(flexray::CHANNEL_A, &bytes);
        let mut expected = bytes.clone();
        expected.extend(&crc.to_be_bytes()[1..]);
        let first = receive(&mut h, 1);
        let mut got = vec![first];
        while got.len() < flexray::words_of(first) {
            got.push(receive(&mut h, 1));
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
    let got = sigrok("flexray_rx", &rxd.borrow(), 60_000_000, "flexray:channel=0:channel_type=A:bitrate=10000000", "flexray=fields:warnings");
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
    let mut h = new_chip(&runtime)?;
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
    h.external = Some(Box::new(|chip, _| {
        let bus = chip.uo_out & 0b111 == 0b111;
        drive(chip, 0, bus);
    }));
    let line = record(&mut h, |chip| chip.uo_out & 0b111 == 0b111);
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
        let empty = h.read(reg::FSTAT) >> 8;
        for sm in 0..4 {
            if empty >> sm & 1 == 0 {
                fifos[sm].push(h.read(reg::rxf(sm as u8)));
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
        feed(&mut h, 0, &words, |h| drain(h, &mut fifos));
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
        assert_eq!(h.read(reg::IRQ), 0, "frame {index}: no flag left, no stuff error");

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

#[test]
fn em4100_rfid_tags() -> TestResult {
    use programs::{em4100, manchester};
    // A tag emulated by manchester::tx (SM0, 2 % slow) and the reader's
    // manchester::rx (SM1): half bits of 8 steps.
    let (tx, rx) = (manchester::tx(8), manchester::rx(8));
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, ..Pins::default() } });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins: Pins { in_base: 8, jmp_pin: 8, ..Pins::default() } });
        h.set_clkdiv(0, 1, 10);
        h.external = Some(Box::new(|chip, _| {
            let level = out_pin(chip, 0);
            drive(chip, 0, level);
        }));
        let line = capture(&mut h, vec![output(0)]);
        h.enable(0b11);
        let mut got = Vec::new();
        let words = [em4100::words(0x01, 0x0012_3456, 3), em4100::words(0xA5, 0xDEAD_BEEF, 3)].concat();
        feed(&mut h, 0, &words, |h| {
            while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                got.push(h.read(reg::rxf(1)));
            }
        });
        for _ in 0..40 {
            h.ticks(500);
            while h.read(reg::FSTAT) >> 9 & 1 == 0 {
                got.push(h.read(reg::rxf(1)));
            }
        }
        let tags = em4100::decode(&got);
        // The receiver locks during the first frame; the last one may still
        // be in its ISR.
        assert!(tags.len() >= 4, "{tags:x?}");
        assert!(tags.iter().all(|&t| t == (0x01, 0x0012_3456) || t == (0xA5, 0xDEAD_BEEF)), "{tags:x?}");
        assert!(tags.contains(&(0x01, 0x0012_3456)) && tags.contains(&(0xA5, 0xDEAD_BEEF)));
        // sigrok's EM4100 decoder: 64 coil periods of 125 kHz a bit (32
        // clocks here).
        let got = sigrok("em4100", &line.borrow(), 62_500, "em4100:data=0:polarity=active-low", "em4100=tag:rowparity-err:colparity-err");
        let (a, b) = ("Tag: 0100123456", "Tag: A5DEADBEEF");
        assert_eq!(got[..5], [a, a, a, b, b], "{got:?}");
        // manchester::rx against sigrok on the same line: one list of tags
        // is a run of the other (the reader locks during the first frame,
        // sigrok does not annotate the last one).
        let read: Vec<String> = tags.iter().map(|(v, s)| format!("Tag: {v:02X}{s:08X}")).collect();
        let (short, long) = if read.len() <= got.len() { (&read, &got) } else { (&got, &read) };
        assert!(short.len() >= 4 && long.windows(short.len()).any(|w| w == short.as_slice()), "reader {read:?}, sigrok {got:?}");
        // A known frame: version 0x01, serial 0x00123456.
        let f = em4100::frame(0x01, 0x0012_3456);
        assert_eq!(f[9..14], [false, false, false, false, false], "row 0: 0, even parity");
        assert_eq!(f[14..19], [false, false, false, true, true], "row 1: 1, parity 1");
    })
}

#[test]
fn qi_power_receiver_packets() -> TestResult {
    use programs::{bmc, qi, spdif};
    // Signal strength, a control error of -3, received power: sent by
    // spdif::tx in bi-phase (bmc::encode), read by bmc::rx; half bits of 8
    // clocks instead of 250 us.
    let packets: [(u8, Vec<u8>); 3] = [(qi::SIGNAL_STRENGTH, vec![0x80]), (qi::CONTROL_ERROR, vec![(-3i8) as u8]), (qi::RECEIVED_POWER, vec![0x40])];
    // The line rests low for 32 bit times between packets.
    let mut words = bmc::encode(&[false; 4]);
    for (header, message) in &packets {
        words.extend(bmc::encode(&qi::bits(*header, message, 11)));
        words.extend([0, 0]);
    }
    words.extend(bmc::encode(&[false; 64]));
    let (tx, rx) = (spdif::tx(), bmc::rx(8));
    with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 7, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 0, pins });
        loopback(&mut h);
        let line = capture(&mut h, vec![output(0)]);
        h.set_quad(true);
        h.enable(0b11);
        let mut got = Vec::new();
        feed(&mut h, 0, &words, |h| drain(h, 1, &mut got));
        for _ in 0..20 {
            h.ticks(500);
            drain(&mut h, 1, &mut got);
        }
        assert_eq!(qi::decode(&bmc::bits(&got)), packets.to_vec());
        // sigrok's Qi decoder: 2 kbit/s, a half bit of 8 clocks.
        let got = sigrok("qi", &line.borrow(), 32_000, "qi:qi=0", "qi=packet-data:packet-checksum-ok:packet-checksum-err");
        assert_eq!(got, ["Signal Strength: 128", "Checksum OK", "Control Error: -3", "Checksum OK", "Received Power: 64", "Checksum OK"]);
    })
}
