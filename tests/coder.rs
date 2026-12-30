//! Line coder tests: the chip's coded output and input are compared, cycle
//! by cycle, with the reference model in `ferisc_test::coder`.

use ferisc::config::{Coder, Pins};
use ferisc::{Program, code};
use ferisc_test::Chip;
use ferisc_test::coder::{
    CRC32_POLY, LineCode, Stuff, bytes_msb_first, crc, crc_wide, lsb_first, manchester_decode,
    manchester_encode, msb_first,
};
use ferisc_test::harness::{Harness, SmSetup, reg};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn with_chip(f: impl FnOnce(Harness<'_>)) -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    f(Harness::new(chip));
    Ok(())
}

/// CRC-15 of CAN, top-aligned in the 16-bit register.
const CAN_POLY: u16 = 0x4599 << 1;
const USB_POLY: u16 = 0x8005;

fn can_coder(tx: bool, bit_steps: u8) -> Coder {
    Coder {
        tx,
        rx: !tx,
        stuff_len: 5,
        bit_steps,
        crc_poly: CAN_POLY,
        ..Coder::default()
    }
}

fn usb_coder(tx: bool, bit_steps: u8) -> Coder {
    Coder {
        tx,
        rx: !tx,
        nrzi: true,
        stuff_ones: true,
        stuff_len: 6,
        bit_steps,
        crc_poly: USB_POLY,
        ..Coder::default()
    }
}

/// Packs bits into FIFO words: first bit at the top for left shifts, at the
/// bottom for right shifts.
fn pack(bits: &[bool], right: bool) -> Vec<u32> {
    bits.chunks(32)
        .map(|chunk| {
            chunk.iter().enumerate().fold(0u32, |word, (i, &bit)| {
                word | u32::from(bit) << if right { i } else { 31 - i }
            })
        })
        .collect()
}

fn random_bits(seed: u64, count: usize) -> Vec<bool> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    (0..count)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state & 1 == 1
        })
        .collect()
}

/// Whether the line code puts a stuff bit after the very last data bit.
fn ends_with_stuff(code: LineCode, bits: &[bool], idle: bool) -> bool {
    code.encode(bits, idle).len() == code.encode(&bits[..bits.len() - 1], idle).len() + 2
}

#[test]
fn codectrl_register() -> TestResult {
    with_chip(|mut h| {
        assert_eq!(h.read(reg::codectrl(0)), 0, "the coder is off after reset");
        h.write(reg::codectrl(2), 0xFFFF_FFFF);
        assert_eq!(h.read(reg::codectrl(2)), 0x0000_3FFF);
        assert_eq!(h.read(reg::codectrl(1)), 0);
        assert_eq!(usb_coder(true, 11).to_codectrl(), 0x0A6D);
        assert_eq!(usb_coder(true, 11).to_crcpoly(), 0x8005_0000, "CRC-16 at the top of CRCPOLY");
    })
}

#[test]
fn crcpoly_register() -> TestResult {
    with_chip(|mut h| {
        for sm in 0..4 {
            assert_eq!(h.read(reg::crcpoly(sm)), CRC32_POLY, "IEEE 802.3 after reset");
        }
        h.write(reg::crcpoly(1), 0x1EDC_6F41);
        assert_eq!(h.read(reg::crcpoly(1)), 0x1EDC_6F41);
        assert_eq!(h.read(reg::crcpoly(0)), CRC32_POLY);
        assert_eq!(h.read(reg::crcpoly(2)), CRC32_POLY);
        let coder = Coder {
            crc32: true,
            ..Coder::default()
        };
        assert_eq!(coder.to_crcpoly(), CRC32_POLY, "0 stands for IEEE 802.3");
        assert_eq!(Coder::default().to_crcpoly(), 0, "no CRC");
        assert_eq!(
            Coder {
                crc_poly32: 0x1EDC_6F41,
                ..coder
            }
            .to_crcpoly(),
            0x1EDC_6F41
        );
    })
}

/// Sends a bit count, then that many bits and their CRC-15, bit-stuffed.
fn can_tx_program(bit_steps: u8) -> Program {
    code! {
        out_count = 1;
        set_count = 1;
        shift(autopull, out_right = false);
        coder = can_coder(true, bit_steps);
        set(pins, 1); // recessive; also clears the coder
        shift_out(x, 32); // number of bits, minus one
        crc = null;
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        osr = crc;
        x = 14;
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        set(pins, 1); // CRC delimiter, after a stuff bit that is still due
        irq_set(0);
        loop {}
    }
}

/// Runs the CAN transmit program on `bits` and returns the line, one sample
/// per system clock, from the start of the first bit.
fn run_can_tx(
    bits: &[bool],
    clkdiv: u16,
    bit_steps: u8,
) -> Result<Vec<bool>, Box<dyn std::error::Error>> {
    let program = can_tx_program(bit_steps);
    let samples = Rc::new(RefCell::new(Vec::new()));
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    let mut h = Harness::new(chip);
    h.load(&program);
    h.configure(
        0,
        &program,
        SmSetup {
            clkdiv,
            pins: Pins {
                out_base: 8,
                set_base: 8,
                ..Pins::default()
            },
        },
    );
    h.write(reg::txf(0), bits.len() as u32 - 1);
    let words = pack(bits, false);
    assert!(words.len() <= 3, "the test preloads the FIFO");
    for word in words {
        h.write(reg::txf(0), word);
    }
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 1 == 1)
    }));
    h.enable(1);
    let period = (usize::from(clkdiv) + 1) * usize::from(bit_steps);
    h.ticks(period * (bits.len() * 5 / 4 + 40) + 100);
    h.monitor = None;
    assert_eq!(h.read(reg::IRQ) & 1, 1, "the program reached its end");
    assert_eq!(
        h.read(reg::IRQ) & 0xF0,
        0,
        "no stuff error on a transmitter"
    );
    let samples = samples.borrow();
    let start = samples
        .windows(2)
        .position(|w| w[0] && !w[1])
        .expect("a falling edge")
        + 1;
    Ok(samples[start..].to_vec())
}

/// Checks that `samples` holds each level of `line` for exactly `period` clocks.
fn assert_line(samples: &[bool], line: &[bool], period: usize, what: &str) {
    for (index, &level) in line.iter().enumerate() {
        let window = &samples[index * period..(index + 1) * period];
        assert!(
            window.iter().all(|&s| s == level),
            "{what}: level {index} of {} should be {level} for {period} clocks, got {window:?}",
            line.len()
        );
    }
}

fn can_stream(bits: &[bool]) -> Vec<bool> {
    let mut stream = bits.to_vec();
    stream.extend(msb_first(u32::from(crc(15, 0x4599, 0, bits)), 15));
    stream
}

#[test]
fn can_tx_stuffing_and_crc() -> TestResult {
    let mut cases: Vec<Vec<bool>> = vec![
        // A classic frame start: SOF, ID 0x123, RTR, IDE, r0, DLC 2, 2 bytes.
        [
            msb_first(0x123, 12),
            msb_first(0b000_0010, 7),
            bytes_msb_first(&[0xA5, 0x0F]),
        ]
        .concat(),
        // Long runs: a stuff bit every four bits.
        vec![false; 40],
        [vec![false], vec![true; 31], vec![false; 32]].concat(),
    ];
    for seed in 1..=3 {
        let mut bits = random_bits(seed, 60 + 9 * seed as usize);
        bits[0] = false;
        cases.push(bits);
    }
    // A frame whose last CRC bit completes a run, so the stuff bit comes
    // after the last coded bit and ahead of the delimiter.
    let trailing = (10..)
        .map(|seed| {
            let mut bits = random_bits(seed, 50);
            bits[0] = false;
            bits
        })
        .find(|bits| ends_with_stuff(LineCode::CAN, &can_stream(bits), true))
        .unwrap();
    cases.push(trailing);

    for (number, bits) in cases.iter().enumerate() {
        let mut line = LineCode::CAN.encode(&can_stream(bits), true);
        // CRC delimiter and idle bus.
        line.extend([true; 6]);
        for (clkdiv, bit_steps) in [(1, 5), (0, 4)] {
            let samples = run_can_tx(bits, clkdiv, bit_steps)?;
            let period = (usize::from(clkdiv) + 1) * usize::from(bit_steps);
            assert_line(
                &samples,
                &line,
                period,
                &format!("case {number}, {period} clocks per bit"),
            );
        }
    }
    Ok(())
}

#[test]
fn usb_tx_nrzi_stuffing_and_crc() -> TestResult {
    // USB low-speed data packet: SYNC and PID, payload, CRC-16, end of
    // packet. First OUT/SET pin is D-, second is D+.
    let program = code! {
        out_count = 2;
        set_count = 2;
        shift(autopull);
        coder = usb_coder(true, 11);
        set(pins, 1); // J; also clears the coder
        shift_out(x, 32); // payload bits, minus one
        y = 15;
        for _ in 0..=y {
            shift_out(pins, 1); // SYNC and PID, outside the CRC
        }
        crc = !null;
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        osr = !crc;
        y = 15;
        for _ in 0..=y {
            shift_out(pins, 1);
        }
        set(pins, 0); // SE0, after a stuff bit that is still due
        set(pins, 0);
        set(pins, 1); // J
        irq_set(0);
        loop {}
    };
    let mut payloads: Vec<Vec<u8>> = vec![
        vec![0x00, 0x01, 0x02, 0x03],
        // Ones that run from the PID into the payload, and a long run inside.
        vec![0x0F, 0xFF, 0xFF, 0xFF, 0x7E, 0x80, 0x01, 0xFC],
        vec![0x23],
    ];
    // A packet whose CRC ends with six ones: the stuff bit precedes SE0.
    let packet_bits = |payload: &[u8]| {
        let data = lsb_first(payload);
        let check = !crc(16, USB_POLY, 0xFFFF, &data);
        [
            lsb_first(&[0x80, 0xC3]),
            data,
            msb_first(u32::from(check), 16),
        ]
        .concat()
    };
    let trailing = (1u64..)
        .map(|seed| pack(&random_bits(seed, 32), true)[0].to_le_bytes().to_vec())
        .find(|payload| ends_with_stuff(LineCode::USB, &packet_bits(payload), true))
        .unwrap();
    payloads.push(trailing);

    for (number, payload) in payloads.iter().enumerate() {
        let samples = Rc::new(RefCell::new(Vec::new()));
        let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
        let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
        let mut h = Harness::new(chip);
        // 3 clocks per step, 11 steps per bit: 33 clocks, 1.5 Mbit/s at 50 MHz.
        h.load(&program);
        h.configure(
            1,
            &program,
            SmSetup {
                clkdiv: 2,
                pins: Pins {
                    out_base: 8,
                    set_base: 8,
                    ..Pins::default()
                },
            },
        );
        h.write(reg::txf(1), payload.len() as u32 * 8 - 1);
        let head_and_payload = [lsb_first(&[0x80, 0xC3]), lsb_first(payload)].concat();
        for word in pack(&head_and_payload, true) {
            h.write(reg::txf(1), word);
        }
        let sink = samples.clone();
        h.monitor = Some(Box::new(move |chip, _| {
            sink.borrow_mut().push(chip.uo_out & 3)
        }));
        h.enable(0b10);
        h.ticks(33 * (head_and_payload.len() * 7 / 6 + 40));
        h.monitor = None;
        assert_eq!(
            h.read(reg::IRQ),
            1,
            "the program reached its end, without stuff errors"
        );

        let line = LineCode::USB.encode(&packet_bits(payload), true);
        // D- carries the level and D+ its complement; then SE0 for two bits and J.
        let mut symbols: Vec<u8> = line
            .iter()
            .map(|&level| if level { 0b01 } else { 0b10 })
            .collect();
        symbols.extend([0, 0, 0b01, 0b01, 0b01]);
        let samples = samples.borrow();
        let start = samples
            .iter()
            .position(|&s| s == 0b10)
            .expect("the first K");
        assert!(
            samples[..start].iter().rev().take(20).all(|&s| s == 0b01),
            "idle J before the packet"
        );
        for (index, &symbol) in symbols.iter().enumerate() {
            let window = &samples[start + index * 33..start + (index + 1) * 33];
            assert!(
                window.iter().all(|&s| s == symbol),
                "packet {number}: symbol {index} of {} should be {symbol:02b}, got {window:?}",
                symbols.len()
            );
        }
    }
    Ok(())
}

/// Receives `count` coded bits from `line` (one level per 10 clocks), the
/// CRC register seeded with ones or zeros, and returns the FIFO words: the
/// bits, then the CRC register; and the IRQ flags.
fn run_rx(
    coder: Coder,
    seed_ones: bool,
    right: bool,
    line: Vec<bool>,
    idle: bool,
    count: usize,
) -> Result<(Vec<u32>, u32), Box<dyn std::error::Error>> {
    run_rx_at(coder, seed_ones, right, line, idle, count, 10.0)
}

/// `run_rx` with one level per `level_clocks` clocks on the line, while the
/// receiver still expects 10.
fn run_rx_at(
    coder: Coder,
    seed_ones: bool,
    right: bool,
    line: Vec<bool>,
    idle: bool,
    count: usize,
    level_clocks: f64,
) -> Result<(Vec<u32>, u32), Box<dyn std::error::Error>> {
    let program = code! {
        shift(autopush, autopull, in_right = right, out_right = right);
        coder = coder;
        set(pins, idle); // no SET pins: only tells the coder the idle level
        shift_out(x, 32); // number of bits, minus one
        if seed_ones {
            crc = !null;
        } else {
            crc = null;
        }
        wait(pin(0) == !idle).delay(1); // first edge, then to the middle of the bit
        for _ in 0..=x {
            shift_in(pins, 1);
        }
        set(pins, idle); // takes a stuff bit that is still due
        push();
        isr = crc;
        push();
        loop {}
    };
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    let mut h = Harness::new(chip);
    // RX on GPIO 8 = ui_in[3]; 2 clocks per step, 5 steps per bit.
    h.load(&program);
    h.configure(
        3,
        &program,
        SmSetup {
            clkdiv: 1,
            pins: Pins {
                in_base: 8,
                ..Pins::default()
            },
        },
    );
    h.write(reg::txf(3), count as u32 - 1);
    let levels = line.len();
    let start = h.cycle + 400;
    h.external = Some(Box::new(move |chip, cycle| {
        let level = if cycle < start {
            idle
        } else {
            line.get(((cycle - start) as f64 / level_clocks) as usize)
                .copied()
                .unwrap_or(idle)
        };
        chip.ui_in = (chip.ui_in & !0b1000) | (u8::from(level) << 3);
    }));
    h.ticks(20);
    h.enable(0b1000);
    h.ticks(400 + (level_clocks * (levels + 20) as f64) as usize);
    let words = count.div_ceil(32) + 1;
    let got = (0..words).map(|_| h.read(reg::rxf(3))).collect();
    Ok((got, h.read(reg::IRQ)))
}

#[test]
fn can_rx_destuffing_and_crc() -> TestResult {
    let coder = Coder {
        bit_steps: 5,
        ..can_coder(false, 5)
    };
    for seed in 1..=4u64 {
        let mut bits = if seed == 4 {
            vec![false; 45]
        } else {
            random_bits(seed + 100, 37 + 8 * seed as usize)
        };
        bits[0] = false;
        // Bits only: the FIFO returns them and the CRC register.
        let line = LineCode::CAN.encode(&bits, true);
        let (words, irq) = run_rx(coder, false, false, line, true, bits.len())?;
        let mut expected = pack(&bits, false);
        let last = expected.len() - 1;
        expected[last] >>= 32 - bits.len() % 32;
        expected.push(u32::from(crc(15, 0x4599, 0, &bits)) << 17);
        assert_eq!(words, expected, "seed {seed}");
        assert_eq!(irq, 0, "seed {seed}: no stuff error");

        // Bits and their CRC: the register ends at zero.
        let stream = can_stream(&bits);
        let line = LineCode::CAN.encode(&stream, true);
        let (words, irq) = run_rx(coder, false, false, line, true, stream.len())?;
        assert_eq!(*words.last().unwrap(), 0, "seed {seed}: CRC residue");
        assert_eq!(irq, 0);
    }
    // A stream that ends with a stuff bit, taken by the closing `set pins`.
    let trailing = (200..)
        .map(|seed| {
            let mut bits = random_bits(seed, 40);
            bits[0] = false;
            bits
        })
        .find(|bits| ends_with_stuff(LineCode::CAN, bits, true))
        .unwrap();
    let mut line = LineCode::CAN.encode(&trailing, true);
    let (words, irq) = run_rx(coder, false, false, line.clone(), true, trailing.len())?;
    assert_eq!(
        words[..2],
        [pack(&trailing, false)[0], pack(&trailing, false)[1] >> 24]
    );
    assert_eq!(irq, 0);
    // The same stream with its last stuff bit inverted is a stuff error on
    // state machine 3: flag 7.
    let last = line.len() - 1;
    line[last] = !line[last];
    let (_, irq) = run_rx(coder, false, false, line, true, trailing.len())?;
    assert_eq!(irq, 1 << 7);
    Ok(())
}

#[test]
fn usb_rx_nrzi_destuffing_and_crc() -> TestResult {
    let coder = usb_coder(false, 5);
    assert_eq!(coder.stuff_len, 6);
    assert!(matches!(LineCode::USB.stuff, Some(Stuff::Ones(6))));
    for payload in [
        vec![0x00u8, 0x01, 0x02, 0x03],
        vec![0xFE, 0xFF, 0xFF, 0x3F, 0x55],
        vec![0x80, 0x7F, 0xFF],
    ] {
        let data = lsb_first(&payload);
        let check = !crc(16, USB_POLY, 0xFFFF, &data);
        let stream = [data, msb_first(u32::from(check), 16)].concat();
        // Start from idle J with a zero, as the end of a SYNC would.
        let stream = [vec![false], stream].concat();
        let line = LineCode::USB.encode(&stream, true);
        let (words, irq) = run_rx(coder, true, true, line, true, stream.len())?;
        assert_eq!(irq, 0, "{payload:02x?}");
        let mut expected = pack(&stream, true);
        let last = expected.len() - 1;
        if stream.len() % 32 != 0 {
            expected[last] <<= 32 - stream.len() % 32;
        }
        assert_eq!(words[..words.len() - 1], expected[..], "{payload:02x?}");
        // The leading zero went through the CRC as well, so compare with the model.
        let register = crc(16, USB_POLY, 0xFFFF, &stream);
        assert_eq!(
            *words.last().unwrap(),
            u32::from(register.reverse_bits()),
            "{payload:02x?}"
        );
    }
    Ok(())
}

/// Words the receive program pushes for `bits`: left-shifted, the last word
/// right-aligned.
fn rx_words(bits: &[bool]) -> Vec<u32> {
    let mut words = pack(bits, false);
    let last = words.len() - 1;
    if !bits.len().is_multiple_of(32) {
        words[last] >>= 32 - bits.len() % 32;
    }
    words
}

#[test]
fn resync_follows_a_transmitter_with_another_clock() -> TestResult {
    // A CAN frame from a transmitter 4 % fast or slow. Without resync the
    // sample point drifts out of the bit; with it, every edge (at least one
    // every 6 bits thanks to stuffing) brings it back to the middle.
    let mut bits = random_bits(300, 90);
    bits[0] = false;
    let line = LineCode::CAN.encode(&bits, true);
    let coder = can_coder(false, 5);
    for level_clocks in [9.6, 10.4] {
        let (words, irq) = run_rx_at(
            Coder {
                resync: true,
                ..coder
            },
            false,
            false,
            line.clone(),
            true,
            bits.len(),
            level_clocks,
        )?;
        assert_eq!(
            words[..words.len() - 1],
            rx_words(&bits)[..],
            "{level_clocks} clocks per bit, resync"
        );
        assert_eq!(
            irq, 0,
            "{level_clocks} clocks per bit, resync: no stuff error"
        );
        let (words, irq) = run_rx_at(
            coder,
            false,
            false,
            line.clone(),
            true,
            bits.len(),
            level_clocks,
        )?;
        assert!(
            words[..words.len() - 1] != rx_words(&bits)[..] || irq != 0,
            "{level_clocks} clocks per bit: the frame should not survive without resync"
        );
    }
    Ok(())
}

fn manchester_tx_program() -> Program {
    code! {
        out_count = 2;
        set_count = 1;
        shift(autopull, out_right = false);
        coder(tx, manchester, bit_steps = 5);
        set(pins, 1); // idle high; also clears the coder
        shift_out(x, 32); // number of bits, minus one
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        set(pins, 1); // after the second half of the last bit
        irq_set(0);
        loop {}
    }
}

#[test]
fn manchester_tx() -> TestResult {
    for (seed, count) in [(1u64, 16usize), (2, 45), (3, 70)] {
        // The first bit is a one, so the line falls when the frame starts.
        let mut bits = random_bits(seed + 400, count);
        bits[0] = true;
        let program = manchester_tx_program();
        let samples = Rc::new(RefCell::new(Vec::new()));
        let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
        let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
        let mut h = Harness::new(chip);
        h.load(&program);
        h.configure(
            0,
            &program,
            SmSetup {
                clkdiv: 1,
                pins: Pins {
                    out_base: 8,
                    set_base: 8,
                    ..Pins::default()
                },
            },
        );
        h.write(reg::txf(0), count as u32 - 1);
        let words = pack(&bits, false);
        assert!(words.len() <= 3, "the test preloads the FIFO");
        for word in words {
            h.write(reg::txf(0), word);
        }
        let sink = samples.clone();
        h.monitor = Some(Box::new(move |chip, _| {
            sink.borrow_mut().push(chip.uo_out & 3)
        }));
        h.enable(1);
        h.ticks(10 * (2 * count + 40) + 100);
        h.monitor = None;
        assert_eq!(
            h.read(reg::IRQ),
            1,
            "the program reached its end, without errors"
        );
        let samples = samples.borrow();
        let start = samples
            .windows(2)
            .position(|w| w[0] & 1 == 1 && w[1] & 1 == 0)
            .expect("a falling edge")
            + 1;
        let mut line = manchester_encode(&bits);
        line.extend([true; 4]);
        let levels: Vec<bool> = samples[start..].iter().map(|&s| s & 1 == 1).collect();
        assert_line(&levels, &line, 10, &format!("seed {seed}"));
        // The second OUT pin carries the complement.
        assert!(
            samples[start..start + 10 * 2 * count]
                .iter()
                .all(|&s| s == 1 || s == 2),
            "seed {seed}: differential pair"
        );
    }
    Ok(())
}

#[test]
fn manchester_rx() -> TestResult {
    let coder = Coder {
        rx: true,
        manchester: true,
        bit_steps: 5,
        ..Coder::default()
    };
    for (seed, count) in [(1u64, 20usize), (2, 64), (3, 77)] {
        let mut bits = random_bits(seed + 500, count);
        bits[0] = true;
        let line = manchester_encode(&bits);
        assert_eq!(manchester_decode(&line), Ok(bits.clone()));
        for resync in [false, true] {
            let (words, irq) = run_rx(
                Coder { resync, ..coder },
                false,
                false,
                line.clone(),
                true,
                count,
            )?;
            assert_eq!(
                words[..words.len() - 1],
                rx_words(&bits)[..],
                "seed {seed}, resync {resync}"
            );
            assert_eq!(irq, 0, "seed {seed}, resync {resync}: no Manchester error");
        }
        // With resync, a 4 % clock error is no problem: every bit has an edge.
        for level_clocks in [9.6, 10.4] {
            let (words, irq) = run_rx_at(
                Coder {
                    resync: true,
                    ..coder
                },
                false,
                false,
                line.clone(),
                true,
                count,
                level_clocks,
            )?;
            assert_eq!(
                words[..words.len() - 1],
                rx_words(&bits)[..],
                "seed {seed}, {level_clocks} clocks per half bit"
            );
            assert_eq!(irq, 0);
        }
        // A bit without its mid-bit transition sets the error flag of state
        // machine 3.
        let mut broken = line.clone();
        let index = count / 2;
        broken[2 * index] = broken[2 * index + 1];
        assert_eq!(manchester_decode(&broken), Err(index));
        let (_, irq) = run_rx(coder, false, false, broken, true, count)?;
        assert_eq!(irq, 1 << 7, "seed {seed}: Manchester error");
    }
    Ok(())
}

/// CRCs of 17 to 32 bits with a polynomial of their own (`CRCPOLY`): a
/// receiver seeded with ones reads back what the model computes, top-aligned
/// in the register. CRC-17 and CRC-21 are those of CAN FD, CRC-24 the one of
/// Bluetooth LE, CRC-32C the one of iSCSI and ext4.
#[test]
fn rx_crc_any_polynomial() -> TestResult {
    for (seed, width, poly) in [
        (1u64, 32u32, 0x1EDC_6F41u32),
        (2, 17, 0x1_685B),
        (3, 21, 0x10_2899),
        (4, 24, 0x00_065B),
    ] {
        let coder = Coder {
            rx: true,
            bit_steps: 5,
            crc32: true,
            crc_poly32: poly << (32 - width),
            ..Coder::default()
        };
        let mut bits = random_bits(seed + 700, 45);
        bits[0] = false; // the line falls when the frame starts
        let init = (1u32 << (width - 1) << 1).wrapping_sub(1);
        let reg = crc_wide(width, poly, init, &bits) << (32 - width);
        let (words, irq) = run_rx(coder, true, false, bits.clone(), true, bits.len())?;
        assert_eq!(
            *words.last().unwrap(),
            reg,
            "CRC-{width} polynomial {poly:#x}"
        );
        assert_eq!(irq, 0);
    }
    Ok(())
}

#[test]
fn ethernet_rx_crc32() -> TestResult {
    // 10BASE-T style: Manchester, bytes LSB first, FCS = inverted CRC-32
    // sent highest term first. After the FCS the register holds the 802.3
    // residue 0xC704DD7B; `mov isr, crc` with right shifts reads it reversed.
    let coder = Coder {
        rx: true,
        manchester: true,
        resync: true,
        bit_steps: 5,
        crc32: true,
        ..Coder::default()
    };
    for (seed, len) in [(1u64, 6usize), (2, 11)] {
        let frame: Vec<u8> = random_bits(seed + 600, 8 * len)
            .chunks(8)
            .map(|b| b.iter().rev().fold(0u8, |a, &x| a << 1 | u8::from(x)))
            .collect();
        let mut bits = lsb_first(&frame);
        bits[0] = true; // the line falls when the frame starts
        let fcs = !crc_wide(32, CRC32_POLY, 0xFFFF_FFFF, &bits);
        bits.extend(msb_first(fcs, 32));
        let reg = crc_wide(32, CRC32_POLY, 0xFFFF_FFFF, &bits);
        assert_eq!(reg, 0xC704_DD7B);
        let (words, irq) = run_rx(
            coder,
            true,
            true,
            manchester_encode(&bits),
            true,
            bits.len(),
        )?;
        assert_eq!(
            *words.last().unwrap(),
            reg.reverse_bits(),
            "seed {seed}: CRC-32 residue"
        );
        assert_eq!(irq, 0);
    }
    Ok(())
}
