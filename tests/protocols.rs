//! The protocol programs of `ferisc::programs` that use the line coder, run
//! on the whole chip.

use ferisc::{instr, programs};
use ferisc_test::Chip;
use ferisc_test::coder::{LineCode, bytes_msb_first, crc, lsb_first, msb_first};
use ferisc_test::harness::{Coder, Harness, Pins, Shift, SmSetup, reg};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Bits of a classical CAN base data frame from start of frame to the end
/// of the data field.
fn can_frame(id: u16, data: &[u8]) -> Vec<bool> {
    let control = 0b000_0000 | data.len() as u32; // RTR, IDE, r0, DLC
    [msb_first(u32::from(id), 12), msb_first(control, 7), bytes_msb_first(data)].concat()
}

fn pack_msb(bits: &[bool]) -> Vec<u32> {
    bits.chunks(32)
        .map(|chunk| chunk.iter().enumerate().fold(0u32, |word, (i, &bit)| word | u32::from(bit) << (31 - i)))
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
        if let Some(at) = *fault.borrow() {
            if cycle >= at && cycle < at + CAN_BIT as u64 {
                bus = !bus;
            }
        }
        sink.borrow_mut().push(bus);
        chip.ui_in = (chip.ui_in & !0b1000) | (u8::from(bus) << 3);
    }));

    let coder = Coder { stuff_len: 5, bit_steps: 10, crc_poly: 0x4599 << 1, ..Coder::default() };
    let tx_pins = Pins { out_base: 8, out_count: 1, set_base: 8, set_count: 1, in_base: 8, ..Pins::default() };
    let tx_shift = Shift { autopull: true, out_right: false, in_right: false, ..Shift::default() };
    h.load_into(0b01, &tx);
    h.configure(0, &tx, SmSetup { clkdiv: 4, pins: tx_pins, shift: tx_shift, coder: Coder { tx: true, ..coder }, ..SmSetup::default() });
    let rx_pins = Pins { out_base: 9, out_count: 1, set_base: 9, set_count: 1, in_base: 8, ..Pins::default() };
    let rx_shift = Shift { autopush: true, in_right: false, out_right: true, ..Shift::default() };
    h.load_into(0b10, &rx);
    h.configure(1, &rx, SmSetup { clkdiv: 4, pins: rx_pins, shift: rx_shift, coder: Coder { rx: true, ..coder }, ..SmSetup::default() });

    // Both TX pins recessive.
    h.exec(0, instr!(set(pins, 1)));
    h.exec(1, instr!(set(pins, 1)));
    h.ticks(20);
    trace.borrow_mut().clear();
    h.enable(0b11);
    CanBus { h, trace, glitch }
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

/// Levels of the bus, one per bit, from the first falling edge at or after
/// clock `from`; also returns the clock of that edge.
fn bus_bits(trace: &[bool], from: usize, count: usize) -> (Vec<bool>, usize) {
    let start = from + trace[from..].windows(2).position(|w| w[0] && !w[1]).expect("a start of frame") + 1;
    let bits = (0..count).map(|i| trace[start + i * CAN_BIT + CAN_BIT / 2]).collect();
    (bits, start)
}

#[test]
fn can_frames_loop_back_with_acknowledge() -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&SpadeModelConfig::default())?;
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
        let stream = [frame.clone(), msb_first(u32::from(crc(15, 0x4599, 0, frame)), 15)].concat();
        let (words, ack) = bus.collect(stream.len().div_ceil(32));
        assert_eq!(words, received_words(&stream), "frame {number}: received bits");
        assert_eq!(ack, 0, "frame {number}: acknowledged");
        assert_eq!(bus.h.read(reg::IRQ), 0, "frame {number}: no CRC or stuff error");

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
                assert_eq!((clock - start) % CAN_BIT, 0, "frame {number}: edge off the bit grid");
            }
        }
        from = start + line.len() * CAN_BIT - CAN_BIT;
    }
    Ok(())
}

#[test]
fn can_receiver_rejects_a_corrupted_frame() -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&SpadeModelConfig::default())?;
    let mut bus = can_bus(chip);

    let frame = can_frame(0x2A5, &[0x11, 0x22, 0x33]);
    let stream = [frame.clone(), msb_first(u32::from(crc(15, 0x4599, 0, &frame)), 15)].concat();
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
    // Find the start of frame, then schedule the fault.
    while bus.trace.borrow().last() != Some(&false) {
        bus.h.tick();
    }
    let start = bus.h.cycle - 1;
    *bus.glitch.borrow_mut() = Some(start + (flipped * CAN_BIT) as u64);
    bus.h.ticks(CAN_BIT * (line.len() + 45));
    let (_, ack) = bus.collect(stream.len().div_ceil(32));
    assert_eq!(ack, 1, "nobody acknowledged");
    assert_eq!(bus.h.read(reg::IRQ), 1 << 1, "CRC error flag, no stuff error");
    bus.h.write(reg::IRQ, 1 << 1);

    // The node recovers: the next frame goes through.
    *bus.glitch.borrow_mut() = None;
    let frame = can_frame(0x055, &[0x99]);
    let stream = [frame.clone(), msb_first(u32::from(crc(15, 0x4599, 0, &frame)), 15)].concat();
    bus.queue(&frame);
    bus.h.ticks(CAN_BIT * (stream.len() * 5 / 4 + 45));
    let (words, ack) = bus.collect(stream.len().div_ceil(32));
    assert_eq!(words, received_words(&stream));
    assert_eq!(ack, 0);
    assert_eq!(bus.h.read(reg::IRQ), 0);
    Ok(())
}

fn pack_lsb(bits: &[bool]) -> Vec<u32> {
    bits.chunks(32)
        .map(|chunk| chunk.iter().enumerate().fold(0u32, |word, (i, &bit)| word | u32::from(bit) << i))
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

#[test]
fn hdlc_frames() -> TestResult {
    let program = programs::hdlc::tx();
    let samples = Rc::new(RefCell::new(Vec::new()));
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&SpadeModelConfig::default())?;
    let mut h = Harness::new(chip);
    // 25 clocks per step, 4 steps per bit: 500 kbit/s, slow enough for the
    // host to queue the payload while the opening flag goes out.
    let period = 100;
    let pins = Pins { out_base: 8, out_count: 1, set_base: 8, set_count: 1, ..Pins::default() };
    let shift = Shift { autopull: true, out_right: true, ..Shift::default() };
    let coder = Coder { tx: true, stuff_ones: true, stuff_len: 5, bit_steps: 4, crc_poly: 0x1021, ..Coder::default() };
    h.load(&program);
    h.configure(2, &program, SmSetup { clkdiv: 24, pins, shift, coder, ..SmSetup::default() });
    h.exec(2, instr!(set(pins, 1)));
    h.ticks(60);
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push(chip.uo_out & 1)));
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
        let line = [&flag[..], &LineCode::HDLC.encode(&stream, false), &flag[..], &[true; 4][..]].concat();
        let symbols: Vec<u8> = line.iter().map(|&level| u8::from(level)).collect();
        let samples = samples.borrow();
        let start = from + samples[from..].iter().position(|&s| s == 0).expect("a flag");
        assert_symbols(&samples[start..], &symbols, period, &format!("payload {payload:02x?}"));
        from = start + symbols.len() * period;
    }
    Ok(())
}

#[test]
fn usb_low_speed_data_packets() -> TestResult {
    let program = programs::usb::tx();
    let samples = Rc::new(RefCell::new(Vec::new()));
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&SpadeModelConfig::default())?;
    let mut h = Harness::new(chip);
    let period = 33;
    let pins = Pins { out_base: 8, out_count: 2, set_base: 8, set_count: 2, ..Pins::default() };
    let shift = Shift { autopull: true, out_right: true, ..Shift::default() };
    let coder = Coder { tx: true, nrzi: true, stuff_ones: true, stuff_len: 6, bit_steps: 11, crc_poly: 0x8005, ..Coder::default() };
    h.load(&program);
    h.configure(0, &program, SmSetup { clkdiv: 2, pins, shift, coder, ..SmSetup::default() });
    h.exec(0, instr!(set(pins, 1))); // idle J
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push(chip.uo_out & 3)));
    h.enable(1);

    // DATA0 then DATA1, as in the data stage of a control transfer.
    let packets: [(u8, &[u8]); 2] = [(0xC3, &[0x80, 0x06, 0x00, 0x01, 0x00, 0x00, 0x12, 0x00]), (0x4B, &[0xFF, 0xFF, 0xFD])];
    let mut from = 0;
    for (pid, payload) in packets {
        let head = [lsb_first(&[0x80, pid]), lsb_first(payload)].concat();
        h.write(reg::txf(0), payload.len() as u32 * 8 - 1);
        for word in pack_lsb(&head) {
            h.write(reg::txf(0), word);
        }
        h.ticks(period * (head.len() * 7 / 6 + 40));
        let check = !crc(16, 0x8005, 0xFFFF, &lsb_first(payload));
        let stream = [head, msb_first(u32::from(check), 16)].concat();
        // D- carries the level and D+ its complement, then SE0 for two bits and J.
        let mut symbols: Vec<u8> = LineCode::USB.encode(&stream, true).iter().map(|&l| if l { 0b01 } else { 0b10 }).collect();
        symbols.extend([0, 0, 0b01, 0b01, 0b01]);
        let samples = samples.borrow();
        let start = from + samples[from..].iter().position(|&s| s == 0b10).expect("the first K");
        assert!(samples[from..start].iter().all(|&s| s == 0b01), "idle J between packets");
        assert_symbols(&samples[start..], &symbols, period, &format!("PID {pid:02x}"));
        from = start + symbols.len() * period;
    }
    Ok(())
}
