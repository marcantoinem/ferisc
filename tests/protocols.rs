//! The protocol programs of `ferisc::programs` that use the line coder, run
//! on the whole chip.

use ferisc::config::Pins;
use ferisc::{instr, programs};
use ferisc_test::Chip;
use ferisc_test::coder::{LineCode, bytes_msb_first, crc, lsb_first, msb_first};
use ferisc_test::harness::{Harness, SmSetup, reg};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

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

/// What happened on an I2C bus, decoded from its two lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum I2cEvent {
    Start,
    Stop,
    /// A byte and its ACK bit (true when acknowledged, SDA low).
    Byte(u8, bool),
}

/// Decodes the START and STOP conditions and the 9-bit groups from levels
/// of (SDA, SCL), one pair per clock.
fn i2c_decode(trace: &[(bool, bool)]) -> Vec<I2cEvent> {
    let mut events = Vec::new();
    let mut bits: Vec<bool> = Vec::new();
    for w in trace.windows(2) {
        let ((sda0, scl0), (sda1, scl1)) = (w[0], w[1]);
        if scl0 && scl1 && sda0 && !sda1 {
            events.push(I2cEvent::Start);
            bits.clear();
        } else if scl0 && scl1 && !sda0 && sda1 {
            // The rising edge of SCL before a STOP looks like a first bit.
            assert_eq!(bits.len(), 1, "STOP inside a byte");
            bits.clear();
            events.push(I2cEvent::Stop);
        } else if !scl0 && scl1 {
            bits.push(sda1);
            if bits.len() == 9 {
                let byte = bits[..8].iter().fold(0u8, |b, &bit| b << 1 | u8::from(bit));
                events.push(I2cEvent::Byte(byte, !bits[8]));
                bits.clear();
            }
        }
    }
    events
}

/// The controller on SM0 (SDA GPIO 0, SCL GPIO 1) and a target on SM1 with
/// its START/STOP monitor on SM3 (SDA GPIO 2, SCL GPIO 3), wired to one bus
/// with pull-ups. An external device stretches the clock after every ACK
/// bit.
#[test]
fn i2c_controller_and_target_share_a_bus() -> TestResult {
    use I2cEvent::{Byte, Start, Stop};
    use ferisc::programs::i2c;
    const ADDRESS: u8 = 0x42;
    const STRETCH: u64 = 400;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    let mut h = Harness::new(chip);
    let trace = Rc::new(RefCell::new(Vec::<(bool, bool)>::new()));
    let sink = trace.clone();
    // The stretching device counts SCL falling edges since the last START.
    let (mut edges, mut held_until, mut last) = (0u32, 0u64, (true, true));
    h.external = Some(Box::new(move |chip, cycle| {
        let (out, oe) = (chip.uio_out, chip.uio_oe);
        assert_eq!(out & oe & 0x0F, 0, "an open-drain line driven high");
        let sda = oe & 0b0101 == 0;
        let mut scl = oe & 0b1010 == 0;
        if !scl && last.1 {
            edges += 1;
            if edges % 9 == 0 {
                held_until = cycle + STRETCH;
            }
        }
        if cycle < held_until {
            scl = false;
        }
        if scl && last.1 && sda != last.0 && !sda {
            edges = 0; // START: the next falling edge starts a byte
        }
        last = (sda, scl);
        sink.borrow_mut().push((sda, scl));
        let lines = u8::from(sda) | u8::from(scl) << 1;
        chip.uio_in = lines | lines << 2;
    }));

    let controller = i2c::controller(4);
    let (monitor, target) = (i2c::monitor(0, 2), i2c::target(ADDRESS, 0));
    h.load_into(0b0001, &controller);
    h.load_into(0b0010, &target);
    h.load_into(0b1000, &monitor);
    let bus = |sda: u8| Pins {
        set_base: sda,
        out_base: sda,
        in_base: sda,
        jmp_pin: sda,
        ..Pins::default()
    };
    // 5 clocks per step: a bit is 100 clocks.
    h.configure(
        0,
        &controller,
        SmSetup {
            clkdiv: 4,
            pins: bus(0),
        },
    );
    h.configure(
        1,
        &target,
        SmSetup {
            clkdiv: 0,
            pins: bus(2),
        },
    );
    h.configure(
        3,
        &monitor,
        SmSetup {
            clkdiv: 0,
            pins: Pins {
                in_base: 2,
                jmp_pin: 3,
                ..Pins::default()
            },
        },
    );
    for sm in 0..2 {
        h.exec(sm, instr!(set(pins, 0)));
        h.exec(sm, instr!(set(pindirs, 0)));
    }
    h.enable(0b1011);
    h.ticks(100);

    let run = |h: &mut Harness<'_>, words: &[u32]| -> Vec<u32> {
        for &w in words {
            h.write(reg::txf(0), w);
        }
        h.ticks(words.len() * 1500 + 1000);
        (0..words.len()).map(|_| h.read(reg::rxf(0))).collect()
    };
    let decoded = |trace: &Rc<RefCell<Vec<(bool, bool)>>>| {
        if std::env::var("I2C_DUMP").is_ok() {
            let t = trace.borrow();
            for i in 1..t.len() {
                if t[i] != t[i - 1] {
                    eprintln!("{i}: sda {} scl {}", t[i].0 as u8, t[i].1 as u8);
                }
            }
        }
        let events = i2c_decode(&trace.borrow());
        trace.borrow_mut().clear();
        events
    };
    let w = ADDRESS << 1;

    // A write of two bytes.
    let replies = run(
        &mut h,
        &[
            i2c::write(true, w, false),
            i2c::write(false, 0x10, false),
            i2c::write(false, 0xA5, true),
        ],
    );
    assert_eq!(
        replies,
        [u32::from(w) << 1, 0x10 << 1, 0xA5 << 1],
        "all acknowledged, bytes read back"
    );
    assert_eq!(
        decoded(&trace),
        [
            Start,
            Byte(w, true),
            Byte(0x10, true),
            Byte(0xA5, true),
            Stop
        ]
    );
    assert_eq!(
        [h.read(reg::rxf(1)), h.read(reg::rxf(1))],
        [0x10, 0xA5],
        "the target got the bytes"
    );
    assert_eq!(h.read(reg::FSTAT) >> 8 & 0b10, 0b10, "and nothing more");
    assert_eq!(h.read(reg::IRQ), 1 << 2, "STOP flag");
    h.write(reg::IRQ, 1 << 2);

    // Another address: nobody acknowledges.
    let replies = run(&mut h, &[i2c::write(true, 0x23 << 1, true)]);
    assert_eq!(replies, [(0x23 << 2) | 1]);
    assert_eq!(decoded(&trace), [Start, Byte(0x23 << 1, false), Stop]);
    assert_eq!(
        h.read(reg::FSTAT) >> 8 & 0b10,
        0b10,
        "the target took nothing"
    );

    // A register read: write the register number, repeated START, read
    // three bytes.
    for byte in [0x3C, 0xC3, 0x00] {
        h.write(reg::txf(1), byte);
    }
    let replies = run(
        &mut h,
        &[
            i2c::write(true, w, false),
            i2c::write(false, 0x05, false),
            i2c::write(true, w | 1, false),
            i2c::read(false, false),
            i2c::read(false, false),
            i2c::read(true, true),
        ],
    );
    assert_eq!(
        replies,
        [
            u32::from(w) << 1,
            0x05 << 1,
            u32::from(w | 1) << 1,
            0x3C << 1,
            0xC3 << 1,
            1
        ]
    );
    assert_eq!(
        decoded(&trace),
        [
            Start,
            Byte(w, true),
            Byte(0x05, true),
            Start,
            Byte(w | 1, true),
            Byte(0x3C, true),
            Byte(0xC3, true),
            Byte(0x00, false),
            Stop
        ]
    );
    assert_eq!(h.read(reg::rxf(1)), 0x05);
    assert_eq!(
        h.read(reg::FSTAT) >> 8 & 0b10,
        0b10,
        "the target took nothing more"
    );
    assert_eq!(
        h.read(reg::FSTAT) >> 24 & 0b10,
        0b10,
        "and sent every queued byte"
    );

    // Back to back: the target still follows.
    let replies = run(
        &mut h,
        &[i2c::write(true, w, false), i2c::write(false, 0x77, true)],
    );
    assert_eq!(replies, [u32::from(w) << 1, 0x77 << 1]);
    assert_eq!(h.read(reg::rxf(1)), 0x77);
    Ok(())
}

fn new_chip(runtime: &SpadeRuntime) -> Result<Harness<'_>, Box<dyn std::error::Error>> {
    Ok(Harness::new(runtime.create_model::<Chip>(
        &ferisc_test::harness::model_config(),
    )?))
}

/// Writes a TX FIFO word, waiting while that FIFO is full.
fn queue(h: &mut Harness<'_>, sm: u8, word: u32) {
    while h.read(reg::FSTAT) >> (16 + sm) & 1 == 1 {
        h.ticks(200);
    }
    h.write(reg::txf(sm), word);
}

/// Reads an RX FIFO word, waiting while that FIFO is empty.
fn receive(h: &mut Harness<'_>, sm: u8) -> u32 {
    let mut tries = 0;
    while h.read(reg::FSTAT) >> (8 + sm) & 1 == 1 {
        h.ticks(500);
        tries += 1;
        assert!(tries < 100_000, "nothing came from SM{sm}");
    }
    h.read(reg::rxf(sm))
}

/// Records one output bit at every clock.
fn record(
    h: &mut Harness<'_>,
    bit: impl Fn(&Chip<'_>) -> bool + 'static,
) -> Rc<RefCell<Vec<bool>>> {
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push(bit(chip))));
    samples
}

/// Runs of equal levels: (level, length in clocks).
fn runs(samples: &[bool]) -> Vec<(bool, usize)> {
    let mut runs: Vec<(bool, usize)> = Vec::new();
    for &s in samples {
        match runs.last_mut() {
            Some((level, n)) if *level == s => *n += 1,
            _ => runs.push((s, 1)),
        }
    }
    runs
}

#[test]
fn ws2812_pixels() -> TestResult {
    use ferisc::programs::ws2812;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = ws2812::tx(3, 4, 3);
    h.load(&program);
    // 8 clocks per step: a bit is 80 clocks, high for 24 (0) or 56 (1).
    h.configure(
        0,
        &program,
        SmSetup {
            clkdiv: 7,
            pins: Pins {
                side_base: 8,
                ..Pins::default()
            },
        },
    );
    let line = record(&mut h, |chip| chip.uo_out & 1 == 1);
    h.enable(1);
    let colours = [(0xFF, 0x00, 0x80), (0x12, 0x34, 0x56), (0x00, 0x00, 0x00)];
    for &(r, g, b) in &colours {
        h.write(reg::txf(0), ws2812::rgb(r, g, b));
    }
    h.ticks(3 * 24 * 80 + 2000);
    let expected: Vec<bool> = colours
        .iter()
        .flat_map(|&(r, g, b)| msb_first(u32::from(g) << 16 | u32::from(r) << 8 | u32::from(b), 24))
        .collect();

    let samples = line.borrow();
    let first = samples.iter().position(|&s| s).expect("a first pulse");
    let pulses = runs(&samples[first..]);
    let mut bits = Vec::new();
    for (index, pair) in pulses.chunks(2).enumerate() {
        let (high, len) = pair[0];
        assert!(high);
        bits.push(match len {
            24 => false,
            56 => true,
            other => panic!("pulse {index}: {other} clocks high"),
        });
        if index + 1 < expected.len() {
            assert_eq!(len + pair[1].1, 80, "bit {index}: 80 clocks");
        } else {
            assert!(
                pair.len() == 1 || pair[1].1 > 1000,
                "the line rests low after the last bit"
            );
        }
    }
    assert_eq!(bits, expected);
    Ok(())
}

/// Dallas/Maxim CRC-8 (polynomial x^8 + x^5 + x^4 + 1, reflected).
fn crc8_maxim(bytes: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &byte in bytes {
        let mut b = byte;
        for _ in 0..8 {
            let mix = (crc ^ b) & 1;
            crc >>= 1;
            if mix != 0 {
                crc ^= 0x8C;
            }
            b >>= 1;
        }
    }
    crc
}

#[test]
fn onewire_read_rom() -> TestResult {
    use ferisc::programs::onewire;
    const US: u64 = 60; // clocks per microsecond
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let mut rom = vec![0x28, 0xFF, 0x4C, 0x8A, 0x10, 0x16, 0x03];
    rom.push(crc8_maxim(&rom));
    let rom_bits = lsb_first(&rom);

    // A device on GPIO 4: presence pulse after a reset, then READ ROM.
    #[derive(Debug)]
    enum State {
        Idle,
        Command(u8, u8),
        Rom(usize),
    }
    let present = Rc::new(RefCell::new(true));
    let pulses = Rc::new(RefCell::new(Vec::<u64>::new()));
    let (here, lows) = (present.clone(), pulses.clone());
    let (mut state, mut fell, mut was_low) = (State::Idle, 0u64, false);
    let (mut hold_until, mut presence) = (0u64, (0u64, 0u64));
    h.external = Some(Box::new(move |chip, cycle| {
        assert_eq!(
            chip.uio_out & chip.uio_oe & 1 << 4,
            0,
            "the bus driven high"
        );
        let low = chip.uio_oe & 1 << 4 != 0;
        if low && !was_low {
            fell = cycle;
            if let State::Rom(i) = state
                && !rom_bits[i]
            {
                hold_until = cycle + 30 * US;
            }
        } else if !low && was_low {
            let width = cycle - fell;
            lows.borrow_mut().push(width);
            if width >= 480 * US {
                if *here.borrow() {
                    presence = (cycle + 30 * US, cycle + 150 * US);
                    state = State::Command(0, 0);
                }
            } else {
                state = match state {
                    State::Command(n, value) => {
                        let value = value >> 1 | u8::from(width < 15 * US) << 7;
                        match n + 1 {
                            8 if value == 0x33 => State::Rom(0),
                            8 => State::Idle,
                            n => State::Command(n, value),
                        }
                    }
                    State::Rom(i) if i + 1 < rom_bits.len() => State::Rom(i + 1),
                    _ => State::Idle,
                };
            }
        }
        was_low = low;
        let device_low = cycle < hold_until || (presence.0..presence.1).contains(&cycle);
        let bus = !(low || device_low);
        chip.uio_in = (chip.uio_in & !(1 << 4)) | u8::from(bus) << 4;
    }));

    let program = onewire::controller();
    h.load(&program);
    h.configure(
        1,
        &program,
        SmSetup {
            clkdiv: 59,
            pins: Pins {
                set_base: 4,
                out_base: 4,
                in_base: 4,
                ..Pins::default()
            },
        },
    );
    h.exec(1, instr!(set(pins, 0)));
    h.exec(1, instr!(set(pindirs, 0)));
    h.enable(0b10);

    queue(&mut h, 1, onewire::reset());
    queue(&mut h, 1, onewire::byte(0x33));
    let mut replies = vec![receive(&mut h, 1), receive(&mut h, 1)];
    for _ in 0..8 {
        queue(&mut h, 1, onewire::byte(0xFF));
        replies.push(receive(&mut h, 1));
    }
    assert_eq!(replies[0], 0, "presence pulse");
    assert_eq!(replies[1], 0x33, "the command reads back");
    let got: Vec<u8> = replies[2..].iter().map(|&w| w as u8).collect();
    assert_eq!(got, rom);
    assert_eq!(crc8_maxim(&got), 0, "the ROM passes its CRC");

    // Slot timing as the master drives it: reset, then write-0 and write-1
    // slots.
    let lows = pulses.borrow().clone();
    assert!(
        (480 * US..=520 * US).contains(&lows[0]),
        "reset pulse of {} us",
        lows[0] / US
    );
    for (i, &width) in lows[1..].iter().enumerate() {
        let us = width as f64 / US as f64;
        assert!(
            (5.0..=7.0).contains(&us) || (60.0..=62.0).contains(&us),
            "slot {i}: low for {us} us"
        );
    }

    // Nobody on the bus: no presence pulse.
    *present.borrow_mut() = false;
    queue(&mut h, 1, onewire::reset());
    assert_eq!(receive(&mut h, 1), 1, "no presence pulse");
    Ok(())
}

/// Levels of (DATA, CLK) for frames a PS/2 device sends, one pair per
/// clock: data set while CLK is high, CLK low for `half` clocks.
fn ps2_wave(frames: &[[bool; 11]], half: usize) -> Vec<(bool, bool)> {
    let mut wave = vec![(true, true); 4 * half];
    for frame in frames {
        for &bit in frame {
            wave.extend(std::iter::repeat_n((bit, true), half / 2));
            wave.extend(std::iter::repeat_n((bit, false), half));
            wave.extend(std::iter::repeat_n((bit, true), half / 2));
        }
        wave.extend(std::iter::repeat_n((true, true), 4 * half));
    }
    wave
}

fn ps2_frame(byte: u8, good_parity: bool) -> [bool; 11] {
    let mut frame = [false; 11];
    for i in 0..8 {
        frame[1 + i] = byte >> i & 1 == 1;
    }
    frame[9] = byte.count_ones().is_multiple_of(2) == good_parity;
    frame[10] = true;
    frame
}

#[test]
fn ps2_keyboard_frames() -> TestResult {
    use ferisc::programs::ps2;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = ps2::rx();
    h.load(&program);
    // A step of 4 us at 60 MHz.
    h.configure(
        2,
        &program,
        SmSetup {
            clkdiv: 239,
            pins: Pins {
                in_base: 8,
                ..Pins::default()
            },
        },
    );
    // 'A' pressed and released, then a frame with a parity error. A CLK
    // half period of 2400 clocks: 12.5 kHz at 60 MHz.
    let codes = [0x1C, 0xF0, 0x1C];
    let mut frames: Vec<[bool; 11]> = codes.iter().map(|&c| ps2_frame(c, true)).collect();
    frames.push(ps2_frame(0x5A, false));
    let mut wave = ps2_wave(&frames, 2400);
    // A frame the device gives up after five bits, CLK back high; one the
    // host stops by holding CLK low in its seventh bit; then a whole one.
    let whole = ps2_wave(&[ps2_frame(0x2D, true)], 2400);
    let bit = |n: usize| 4 * 2400 + n * 2 * 2400;
    wave.extend(&whole[..bit(5)]);
    wave.extend(vec![(true, true); 4 * 2400]);
    wave.extend(&whole[..bit(6) + 2400]);
    wave.extend(vec![(true, false); 8 * 2400]);
    wave.extend(&whole);
    let length = wave.len() as u64;
    let start = h.cycle;
    h.external = Some(Box::new(move |chip, cycle| {
        let (data, clk) = wave[((cycle - start).min(length - 1)) as usize];
        chip.ui_in = (chip.ui_in & !0b1_1000) | u8::from(data) << 3 | u8::from(clk) << 4;
    }));
    h.enable(0b100);
    h.ticks(length as usize + 100);
    let words: Vec<u32> = (0..4).map(|_| h.read(reg::rxf(2))).collect();
    let decoded: Vec<_> = words.iter().map(|&w| ps2::decode(w)).collect();
    assert_eq!(
        decoded,
        [Ok(0x1C), Ok(0xF0), Ok(0x1C), Err(ps2::FrameError::Parity)]
    );
    assert_eq!(
        ps2::decode(h.read(reg::rxf(2))),
        Ok(0x2D),
        "the frame after the two cut short"
    );
    assert_eq!(h.read(reg::FSTAT) >> 10 & 1, 1, "five frames, five words");
    Ok(())
}

/// Output of an IR receiver for NEC frames (low during a burst), `unit`
/// clocks per 562.5 us unit. `None` is a repeat code.
fn nec_wave(frames: &[Option<u32>], unit: usize) -> Vec<bool> {
    let mut wave = vec![true; 20 * unit];
    let level = |wave: &mut Vec<bool>, high: bool, units: usize| {
        wave.extend(std::iter::repeat_n(high, units * unit))
    };
    for frame in frames {
        level(&mut wave, false, 16);
        match frame {
            Some(word) => {
                level(&mut wave, true, 8);
                for i in 0..32 {
                    level(&mut wave, false, 1);
                    level(&mut wave, true, if word >> i & 1 == 1 { 3 } else { 1 });
                }
            }
            None => level(&mut wave, true, 4),
        }
        level(&mut wave, false, 1);
        level(&mut wave, true, 70);
    }
    wave
}

#[test]
fn nec_remote_frames() -> TestResult {
    use ferisc::programs::nec;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = nec::rx();
    h.load(&program);
    // 50 clocks per step, 400 per unit: time scaled down from CLKDIV 4218
    // at 60 MHz.
    h.configure(
        3,
        &program,
        SmSetup {
            clkdiv: 49,
            pins: Pins {
                in_base: 8,
                jmp_pin: 8,
                ..Pins::default()
            },
        },
    );
    let nec = |address: u8, command: u8| u32::from_le_bytes([address, !address, command, !command]);
    let first = nec(0x04, 0x08);
    let extended = 0x1234 | u32::from(0x5Au8) << 16 | u32::from(!0x5Au8) << 24;
    let mut wave = nec_wave(&[Some(first), None, None], 400);
    // A short burst in the middle of nowhere: not a leader.
    wave.extend([vec![false; 2 * 400], vec![true; 40 * 400]].concat());
    wave.extend(nec_wave(&[Some(extended)], 400));
    // A receiver that lengthens bursts by 100 us (70 clocks here), as IR
    // receivers do, at the expense of the spaces.
    let mut distorted = Vec::new();
    for (level, n) in runs(&nec_wave(&[Some(first)], 400)) {
        distorted.extend(std::iter::repeat_n(
            level,
            if level { n - 70 } else { n + 70 },
        ));
    }
    wave.extend(distorted);
    // A frame cut after its twelfth bit, then a whole one: the receiver
    // drops the first and reads the second from its leader.
    let cut = nec_wave(&[Some(extended)], 400);
    let twelve_bits: usize = runs(&cut)
        .iter()
        .take(3 + 2 * 12 + 1)
        .map(|&(_, n)| n)
        .sum();
    wave.extend(&cut[..twelve_bits]);
    wave.extend(vec![true; 70 * 400]);
    wave.extend(nec_wave(&[Some(!first)], 400));
    let length = wave.len() as u64;
    let start = h.cycle;
    h.external = Some(Box::new(move |chip, cycle| {
        let level = wave[((cycle - start).min(length - 1)) as usize];
        chip.ui_in = (chip.ui_in & !0b1000) | u8::from(level) << 3;
    }));
    h.enable(0b1000);
    h.ticks(length as usize + 100);
    let words: Vec<u32> = (0..4).map(|_| h.read(reg::rxf(3))).collect();
    assert_eq!(words, [first, nec::REPEAT, nec::REPEAT, extended]);
    assert_eq!(h.read(reg::rxf(3)), first, "the distorted frame");
    assert_eq!(
        h.read(reg::rxf(3)),
        !first,
        "the frame after the one cut short"
    );
    assert_eq!(h.read(reg::FSTAT) >> 11 & 1, 1, "nothing for the glitch");
    Ok(())
}

/// Decodes DMX512 packets from the line, one sample per clock, `bit`
/// clocks per bit: the break and mark-after-break lengths, then the slots.
fn dmx_decode(samples: &[bool], bit: usize) -> Vec<(usize, usize, Vec<u8>)> {
    let mut packets = Vec::new();
    let mut i = 0;
    while let Some(start) = samples[i..].iter().position(|&s| !s) {
        let brk = start + i;
        let brk_len = samples[brk..]
            .iter()
            .position(|&s| s)
            .unwrap_or(samples.len() - brk);
        if brk + brk_len >= samples.len() {
            break;
        }
        let mab = brk + brk_len;
        let mab_len = samples[mab..]
            .iter()
            .position(|&s| !s)
            .unwrap_or(samples.len() - mab);
        let mut slots = Vec::new();
        let mut j = mab + mab_len;
        loop {
            // A start bit: 11 bits, 2 stop bits high.
            let sample = |k: usize| samples[j + k * bit + bit / 2];
            assert!(!sample(0), "start bit");
            slots.push((1..=8).fold(0u8, |b, k| b | u8::from(sample(k)) << (k - 1)));
            assert!(sample(9) && sample(10), "two stop bits");
            j += 11 * bit;
            // The next slot starts within two bits, unless the packet is
            // over: then the line idles, or the next break comes (longer
            // than any slot's low levels).
            match samples[j..].iter().position(|&s| !s) {
                Some(gap) if gap < 2 * bit => {
                    let low = samples[j + gap..]
                        .iter()
                        .position(|&s| s)
                        .unwrap_or(samples.len());
                    if low > 10 * bit {
                        break;
                    }
                    j += gap;
                }
                _ => break,
            }
        }
        packets.push((brk_len, mab_len, slots));
        i = j;
    }
    packets
}

#[test]
fn dmx512_packets() -> TestResult {
    use ferisc::programs::dmx512;
    const US: usize = 60;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = dmx512::tx();
    h.load(&program);
    h.configure(
        0,
        &program,
        SmSetup {
            clkdiv: 59,
            pins: Pins {
                out_base: 8,
                set_base: 8,
                ..Pins::default()
            },
        },
    );
    h.exec(0, instr!(set(pins, 1)));
    h.ticks(2 * US); // the instruction runs on the next step, 1 us apart
    let line = record(&mut h, |chip| chip.uo_out & 1 == 1);
    h.enable(1);
    let packets: [&[u8]; 2] = [
        &[0x00, 0xFF, 0x80, 0x00, 0x01, 0x7F, 0x55, 0xAA, 0x10],
        &[0xCC, 0x01, 0x02],
    ];
    for slots in packets {
        queue(&mut h, 0, slots.len() as u32 - 1);
        for &slot in slots {
            queue(&mut h, 0, u32::from(slot));
        }
    }
    h.ticks(1000 * US);
    let decoded = dmx_decode(&line.borrow(), 4 * US);
    assert_eq!(decoded.len(), 2);
    for ((brk, mab, slots), expected) in decoded.into_iter().zip(packets) {
        assert!(brk >= 92 * US, "break of {} us", brk / US);
        assert!(
            (12 * US..=20 * US).contains(&mab),
            "mark after break of {} us",
            mab / US
        );
        assert_eq!(slots, expected);
    }
    Ok(())
}

/// An I2S receiver: samples (LRCLK, data) on rising BCLK (bit 0 of each
/// sample, LRCLK bit 1, data bit 2); a 16-bit word starts one bit after
/// LRCLK changes. Returns (right channel, word).
fn i2s_words(samples: &[u8]) -> Vec<(bool, u16)> {
    let mut edges = Vec::new();
    for w in samples.windows(2) {
        if w[0] & 1 == 0 && w[1] & 1 == 1 {
            edges.push((w[1] >> 1 & 1 == 1, w[1] >> 2 & 1 == 1));
        }
    }
    let mut words: Vec<(bool, u16)> = Vec::new();
    let mut k = 1;
    while k + 16 < edges.len() {
        if edges[k].0 != edges[k - 1].0 {
            let right = edges[k].0;
            assert!(edges[k..k + 16].iter().all(|e| e.0 == right) || k + 16 == edges.len());
            let value = edges[k + 1..=k + 16]
                .iter()
                .fold(0u16, |v, e| v << 1 | u16::from(e.1));
            words.push((right, value));
            k += 16;
        } else {
            k += 1;
        }
    }
    words
}

#[test]
fn i2s_stereo_samples() -> TestResult {
    use ferisc::programs::i2s;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = i2s::tx(16);
    h.load(&program);
    // BCLK on GPIO 8, LRCLK 9, data 10; 2 clocks per step, BCLK = clk / 4.
    h.configure(
        1,
        &program,
        SmSetup {
            clkdiv: 1,
            pins: Pins {
                side_base: 8,
                out_base: 10,
                ..Pins::default()
            },
        },
    );
    let pins = Rc::new(RefCell::new(Vec::<u8>::new()));
    let sink = pins.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 0b111)
    }));
    let frames: [(u16, u16); 4] = [
        (0x8001, 0x7FFE),
        (0x1234, 0xFEDC),
        (0x0000, 0xFFFF),
        (0xA5A5, 0x5A5A),
    ];
    for (left, right) in frames {
        h.write(reg::txf(1), u32::from(left) << 16 | u32::from(right));
    }
    h.enable(0b10);
    h.ticks(4 * 32 * 4 + 200);

    let samples = pins.borrow();
    let words = i2s_words(&samples);
    // The first left sample has no LRCLK edge before it, as after any start:
    // a receiver takes the words from the first edge on.
    let expected: Vec<(bool, u16)> = frames
        .iter()
        .flat_map(|&(l, r)| [(false, l), (true, r)])
        .skip(1)
        .collect();
    assert_eq!(&words[..expected.len()], &expected[..]);
    // BCLK is a square wave: 2 clocks high, 2 low.
    let start = samples.iter().position(|&s| s & 1 == 1).unwrap();
    for (i, run) in runs(
        &samples[start..start + 4 * 32 * 4]
            .iter()
            .map(|&s| s & 1 == 1)
            .collect::<Vec<_>>(),
    )
    .iter()
    .enumerate()
    {
        assert_eq!(run.1, 2, "BCLK half period {i}");
    }
    Ok(())
}

#[test]
fn i2s_exact_48_khz() -> TestResult {
    // 48 kHz, 16 bits: steps at 3.072 MHz, 19.53125 clocks at 60 MHz. With
    // the fractional divider every frame takes exactly 1,250 clocks.
    use ferisc::programs::i2s;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = i2s::tx(16);
    h.load(&program);
    let pins = Pins {
        side_base: 8,
        out_base: 10,
        ..Pins::default()
    };
    h.configure_at(1, &program, i2s::step_hz(48_000, 16), pins);
    assert_eq!(h.read(reg::clkdiv(1)), 0x0088_0012);
    let samples = Rc::new(RefCell::new(Vec::<u8>::new()));
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 0b111)
    }));
    let frames: Vec<(u16, u16)> = (0..8u16).map(|i| (0x1111 * i, !(0x0F0F * i))).collect();
    for &(left, right) in &frames {
        h.write(reg::txf(1), u32::from(left) << 16 | u32::from(right));
    }
    h.enable(0b10);
    h.ticks(8 * 1250 + 300);
    let samples = samples.borrow();

    let expected: Vec<(bool, u16)> = frames
        .iter()
        .flat_map(|&(l, r)| [(false, l), (true, r)])
        .skip(1)
        .collect();
    assert_eq!(&i2s_words(&samples)[..expected.len()], &expected[..]);
    // LRCLK falls once a frame, exactly every 1,250 clocks (48 kHz).
    let falls: Vec<usize> = samples
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w[0] & 2 != 0 && w[1] & 2 == 0)
        .map(|(i, _)| i)
        .collect();
    assert!(falls.len() >= 6, "{} frames", falls.len());
    for w in falls.windows(2) {
        assert_eq!(w[1] - w[0], 1250, "frame period");
    }
    // BCLK half periods are 19 or 20 clocks (one step each).
    let first = falls[0];
    let bclk: Vec<bool> = samples[first..falls[falls.len() - 1]].iter().map(|&s| s & 1 == 1).collect();
    let halves = runs(&bclk);
    assert!(
        halves[1..halves.len() - 1].iter().all(|r| r.1 == 19 || r.1 == 20),
        "BCLK half periods: {:?}",
        &halves[..8]
    );
    Ok(())
}

#[test]
fn ws2812_exact_800_khz() -> TestResult {
    // (3, 4, 3) steps of 7.5 clocks: every bit exactly 75 clocks (1.25 us).
    use ferisc::programs::ws2812;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = ws2812::tx(3, 4, 3);
    h.load(&program);
    let pins = Pins {
        side_base: 8,
        ..Pins::default()
    };
    h.configure_at(0, &program, 8_000_000, pins);
    assert_eq!(h.read(reg::clkdiv(0)), 0x0080_0006);
    let line = record(&mut h, |chip| chip.uo_out & 1 == 1);
    h.enable(1);
    let colours = [(0xFF, 0x00, 0x80), (0x12, 0x34, 0x56)];
    for &(r, g, b) in &colours {
        h.write(reg::txf(0), ws2812::rgb(r, g, b));
    }
    h.ticks(2 * 24 * 75 + 2000);
    let expected: Vec<bool> = colours
        .iter()
        .flat_map(|&(r, g, b)| msb_first(u32::from(g) << 16 | u32::from(r) << 8 | u32::from(b), 24))
        .collect();
    let samples = line.borrow();
    let first = samples.iter().position(|&s| s).expect("a first pulse");
    let pulses = runs(&samples[first..]);
    let mut bits = Vec::new();
    for (index, pair) in pulses.chunks(2).enumerate().take(expected.len()) {
        let (high, len) = pair[0];
        assert!(high);
        bits.push(match len {
            22 | 23 => false,
            52 | 53 => true,
            other => panic!("pulse {index}: {other} clocks high"),
        });
        if index + 1 < expected.len() {
            assert_eq!(len + pair[1].1, 75, "bit {index}: 75 clocks");
        }
    }
    assert_eq!(bits, expected);
    Ok(())
}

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
    h.external = Some(Box::new(move |chip, _| {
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
    }));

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
        msb_first(IDCODE.reverse_bits(), 32)[..],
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
    assert_eq!(tdo[9..40], msb_first(IDCODE.reverse_bits(), 32)[..31]);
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
    h.external = Some(Box::new(move |chip, _| {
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
    }));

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
    Ok(())
}

#[test]
fn quadrature_counts_both_ways() -> TestResult {
    use ferisc::programs::quadrature;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let program = quadrature::counter();
    h.load(&program);
    h.configure(
        2,
        &program,
        SmSetup {
            clkdiv: 0,
            pins: Pins {
                in_base: 8,
                ..Pins::default()
            },
        },
    );
    // (B, A) on GPIO 9 and 8, from a list of states held for `dwell` clocks.
    let states = Rc::new(RefCell::new(Vec::<u8>::new()));
    let feed = states.clone();
    let mut current = 0u8;
    let mut held = 0u32;
    h.external = Some(Box::new(move |chip, _| {
        held += 1;
        if held >= 40 {
            held = 0;
            let mut queue = feed.borrow_mut();
            if !queue.is_empty() {
                current = queue.remove(0);
            }
        }
        chip.ui_in = (chip.ui_in & !0b1_1000) | current << 3;
    }));
    h.enable(0b100);
    const FORWARD: [u8; 4] = [0b01, 0b11, 0b10, 0b00];
    let mut position = 0i64;
    let mut state_index = 3usize; // at 00
    let count = |h: &mut Harness<'_>| {
        queue(h, 2, 0);
        quadrature::position(receive(h, 2))
    };
    let steps = |forward: bool, n: usize, state_index: &mut usize| {
        let mut list = Vec::new();
        for _ in 0..n {
            *state_index = if forward {
                (*state_index + 1) % 4
            } else {
                (*state_index + 3) % 4
            };
            list.push(FORWARD[*state_index]);
        }
        states.borrow_mut().extend(list);
    };
    assert_eq!(count(&mut h), 0);
    for (forward, n) in [
        (true, 37usize),
        (false, 1),
        (false, 2),
        (false, 47),
        (true, 3),
        (false, 1),
    ] {
        steps(forward, n, &mut state_index);
        h.ticks(n * 40 + 200);
        position += if forward { n as i64 } else { -(n as i64) };
        assert_eq!(
            i64::from(count(&mut h)),
            position,
            "after {n} steps forward={forward}"
        );
    }
    // A jump of two states (a missed step) counts nothing.
    let jump = FORWARD[(state_index + 2) % 4];
    states.borrow_mut().push(jump);
    h.ticks(200);
    assert_eq!(i64::from(count(&mut h)), position);
    // A restart sets the program up again: position 0.
    h.restart(0b100, 0b100);
    assert_eq!(count(&mut h), 0);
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

/// Reads a packet of `len` bytes (from the PID on) from `usb::rx` on state
/// machine `sm`: its data words, then the count word `n`, one or two bits
/// over the packet (the end of packet).
fn usb_packet(h: &mut Harness<'_>, sm: u8, len: usize) -> Vec<u8> {
    let bits = 8 * len;
    let mut words: Vec<u32> = (0..(bits + 2) / 32 + 1).map(|_| receive(h, sm)).collect();
    let n = receive(h, sm) as usize;
    assert!(n == bits + 1 || n == bits + 2, "{n} bits for {len} bytes");
    words.push(n as u32);
    ferisc::programs::usb::packet(&words)
}

#[test]
fn usb_low_speed_device_on_two_state_machines() -> TestResult {
    use ferisc::programs::usb;
    use ferisc_test::usb_host::UsbHost;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    // 1.5 Mbit/s at 60 MHz: 40 clocks per bit, 10 steps of 4 clocks. D- on
    // GPIO 0, D+ on GPIO 1; the receiver on SM2, the transmitter and end of
    // packet detector on SM3 (the 4-word FIFOs).
    let (rx, link) = (usb::rx(10, 2), usb::half_duplex(10, 3, 2));
    h.load_into(0b0100, &rx);
    h.load_into(0b1000, &link);
    let pins = Pins {
        in_base: 0,
        out_base: 0,
        set_base: 0,
        ..Pins::default()
    };
    h.configure(2, &rx, SmSetup { clkdiv: 3, pins });
    h.configure(3, &link, SmSetup { clkdiv: 3, pins });
    let host = Rc::new(RefCell::new(UsbHost::new(40, 0)));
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
            for word in usb::frame(answer) {
                queue(&mut h, 3, word);
            }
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

/// An SPI mode 0 master on the target's pins: MOSI, SCK and CS on GPIO
/// inputs 8 to 10 (`ui[5:3]`), MISO read from GPIO 0, pulled up when no
/// one drives it. Each transfer is a CS level for the whole transfer
/// (`selected`: CS low) and bytes; SCK has `half` clocks per phase.
fn spi_target_run(half: usize) -> TestResult {
    use ferisc::programs::spi;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let (target, select) = (spi::target(8), spi::select());
    h.load_into(0b01, &target);
    h.load_into(0b10, &select);
    h.configure(0, &target, SmSetup { clkdiv: 0, pins: Pins { in_base: 8, out_base: 0, jmp_pin: 10, ..Pins::default() } });
    h.configure(1, &select, SmSetup { clkdiv: 0, pins: Pins { in_base: 10, set_base: 0, ..Pins::default() } });
    // The frames to send, queued before the transfers.
    for byte in [0xA5u32, 0x3C, 0x99] {
        h.write(reg::txf(0), byte << 24);
    }
    // (selected, MOSI bytes): ours, another target's, ours again.
    let transfers: [(bool, &[u8]); 3] = [(true, &[0x12, 0x34]), (false, &[0xDE, 0xAD, 0xBE]), (true, &[0x56, 0x78, 0x9A])];
    // The pins at each clock: (MOSI, SCK, CS), and the clocks where the
    // master samples MISO (its rising SCK edges).
    let mut wave: Vec<(bool, bool, bool)> = vec![(false, false, true); 4 * half];
    let mut samples_at = Vec::new();
    for (selected, bytes) in transfers {
        let cs = !selected;
        wave.extend(std::iter::repeat_n((false, false, cs), 2 * half));
        for &byte in bytes {
            for bit in (0..8).rev().map(|i| byte >> i & 1 == 1) {
                wave.extend(std::iter::repeat_n((bit, false, cs), half));
                samples_at.push((wave.len(), selected));
                wave.extend(std::iter::repeat_n((bit, true, cs), half));
            }
        }
        wave.extend(std::iter::repeat_n((false, false, cs), 2 * half));
        wave.extend(std::iter::repeat_n((false, false, true), 4 * half));
    }
    let length = wave.len();
    let miso = Rc::new(RefCell::new(Vec::new()));
    let sink = miso.clone();
    // The master starts once the state machines run.
    let origin = Rc::new(std::cell::Cell::new(None::<u64>));
    let start = origin.clone();
    h.external = Some(Box::new(move |chip, cycle| {
        let Some(origin) = start.get() else {
            chip.ui_in |= 1 << 5; // CS high
            return;
        };
        let t = (cycle - origin) as usize;
        let (mosi, sck, cs) = wave.get(t).copied().unwrap_or((false, false, true));
        chip.ui_in = (chip.ui_in & !0b11_1000) | u8::from(mosi) << 3 | u8::from(sck) << 4 | u8::from(cs) << 5;
        let driven = chip.uio_oe & 1 == 1;
        let level = !driven || chip.uio_out & 1 == 1;
        sink.borrow_mut().push((level, driven, cs));
    }));
    h.enable(0b11);
    origin.set(Some(h.cycle));
    h.ticks(length + 10);
    let miso = miso.borrow().clone();
    // MISO is driven while CS is low only, a few clocks late (the input
    // synchroniser and `select`).
    for (t, &(_, driven, cs)) in miso.iter().enumerate().skip(8) {
        if miso[t - 8..t].iter().all(|m| m.2 == cs) {
            assert_eq!(driven, !cs, "clock {t}: MISO driven while CS is low only");
        }
    }
    let mut got = Vec::new();
    for chunk in samples_at.chunks(8) {
        let selected = chunk[0].1;
        let byte = chunk.iter().fold(0u8, |b, &(t, _)| b << 1 | u8::from(miso[t].0));
        if selected {
            got.push(byte);
        }
    }
    assert_eq!(got, [0xA5, 0x3C, 0x99, 0xFF, 0xFF], "MISO, half period {half}");
    let received: Vec<u32> = (0..5).map(|_| h.read(reg::rxf(0))).collect();
    assert_eq!(received, [0x12, 0x34, 0x56, 0x78, 0x9A], "MOSI, half period {half}");
    assert_eq!(h.read(reg::FSTAT) >> 8 & 1, 1, "nothing more: the other target's bytes were ignored");
    Ok(())
}

#[test]
fn spi_target() -> TestResult {
    // SCK at clk / 16 and clk / 12.
    spi_target_run(8)?;
    spi_target_run(6)
}
