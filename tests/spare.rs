//! A spare copy of a program (src/spare.rs, docs/spare-copy.md): one of two
//! state machines that run it in step stops at any clock cycle, and the pads
//! of the chip are the same, clock for clock, as if it had not.

use ferisc::ClockDivider;
use ferisc::config::Pins;
use ferisc::{Program, instr, programs};
use ferisc_test::Chip;
use ferisc_test::harness::{CLOCK_HZ, External, Harness, SmSetup, model_config, reg};
use ferisc_test::spare::Pair;
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// (uo[3:0], uio_out, uio_oe) at one clock: uo[7:4] are the host's lanes.
type Pads = (u8, u8, u8);

/// How a copy stops.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fault {
    /// The host retires it.
    Retired,
    /// The host clears its enable bit and its state.
    Reset,
    /// It hangs on an instruction that never completes, still enabled.
    Hung,
    /// The host retires it and loads another program in it, with another
    /// clock divider and other pins.
    Reloaded,
}

/// What a run does to the copies: `after` clocks from the start, `fault` hits
/// state machine `sm`.
#[derive(Clone, Copy)]
struct Hit {
    sm: u8,
    fault: Fault,
    after: usize,
}

struct Case {
    program: Program,
    clkdiv: u32,
    pins: Pins,
    idle: Vec<u16>,
    words: Vec<u32>,
    feeder: Option<u8>,
    /// The other side of the pins, new for each run.
    device: fn() -> Option<External<'static>>,
    /// Words that come back.
    returned: usize,
    /// Clocks from the start to the end of the message.
    clocks: usize,
}

/// Clock at which the host starts the copies.
const START_AT: u64 = 4000;

const MAIN: u8 = 0;
const SPARE: u8 = 1;

fn hit(h: &mut Harness<'_>, pair: &mut Pair, hit: Hit) {
    match hit.fault {
        Fault::Retired => {
            // The write that stops it, without the read of CTRL before it.
            h.enable(!(1 << hit.sm));
            pair.retire(h, hit.sm);
        }
        Fault::Reset => {
            h.restart(1 << hit.sm, !(1 << hit.sm));
        }
        // `wait` on the reserved source.
        Fault::Hung => h.write(reg::exec(hit.sm), 0x2060),
        Fault::Reloaded => {
            h.enable(!(1 << hit.sm));
            pair.retire(h, hit.sm);
            let other = programs::uart::rx(8, 0);
            h.load_into(1 << hit.sm, &other);
            h.configure(hit.sm, &other, SmSetup { clkdiv: 9, pins: Pins { in_base: 3, ..Pins::default() } });
        }
    }
}

fn new_runtime() -> Result<&'static SpadeRuntime, Box<dyn std::error::Error>> {
    Ok(Box::leak(Box::new(SpadeRuntime::new(SpadeRuntimeOptions::default())?)))
}

/// Runs the message of `case` and returns the pads at every clock from the
/// start, and the words that the surviving copy returned.
fn run(runtime: &'static SpadeRuntime, case: &Case, hits: &[Hit]) -> (Vec<Pads>, Vec<u32>) {
    let mut h = Harness::new(runtime.create_model::<Chip>(&model_config()).expect("the model"));
    h.external = (case.device)();
    // The quad link: a stop lands within a few clocks of the start.
    h.set_quad(true);
    let mut pair = Pair::new(MAIN, SPARE);
    if let Some(feeder) = case.feeder {
        pair = pair.fed_by(feeder);
    }
    pair.load(&mut h, &case.program, case.clkdiv, case.pins, &case.idle);
    pair.put(&mut h, &case.words).expect("words queued");
    // Both copies start with a delay, which leaves the host the time to stop
    // one before the message begins.
    let side_bits = u32::from(case.program.side_count);
    for sm in [MAIN, SPARE] {
        h.exec(sm, 0xA042 | (31 >> side_bits) << 8); // nop
        h.ticks(4 * (case.clkdiv as usize & 0xFFFF) + 4);
    }
    assert!(h.cycle < START_AT, "{} clocks to load", h.cycle);
    h.ticks((START_AT - h.cycle) as usize);

    let trace = Rc::new(RefCell::new(Vec::with_capacity(case.clocks + 1000)));
    let sink = trace.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        sink.borrow_mut().push((chip.uo_out & 0x0F, chip.uio_out, chip.uio_oe));
    }));
    pair.start(&mut h);
    let mut survivor = MAIN;
    for &what in hits {
        h.ticks(what.after);
        hit(&mut h, &mut pair, what);
        survivor = if what.sm == MAIN { SPARE } else { MAIN };
    }
    let ran = trace.borrow().len();
    h.ticks(case.clocks.saturating_sub(ran));
    let words = h.read_burst(reg::rxf(survivor), case.returned);
    drop(h);
    let mut pads = Rc::try_unwrap(trace).expect("the harness is gone").into_inner();
    pads.truncate(case.clocks);
    (pads, words)
}

/// Clocks of the message in which the pads change.
fn last_change(pads: &[Pads]) -> usize {
    pads.windows(2).rposition(|w| w[0] != w[1]).expect("a message on the pads") + 1
}

/// Stops each copy in turn, `fault` at every `stride`-th clock of the
/// message, and compares the pads with the run where nothing stops.
fn survives(case: &Case, faults: &[Fault], stride: usize) -> TestResult {
    let runtime = new_runtime()?;
    let (pads, words) = run(runtime, case, &[]);
    let end = last_change(&pads);
    assert!(end + 10 < case.clocks, "the message ends at clock {end}, after the recording");
    let first = pads.windows(2).position(|w| w[0] != w[1]).expect("a message");
    assert!(first > 24, "the message begins at clock {first}, before the first stop");
    let mut runs = 0;
    for &fault in faults {
        for sm in [MAIN, SPARE] {
            for after in (0..end).step_by(stride) {
                let (got, back) = run(runtime, case, &[Hit { sm, fault, after }]);
                if let Some(at) = (0..pads.len()).find(|&i| got[i] != pads[i]) {
                    panic!("SM{sm} {fault:?} after {after}: pads {:?} instead of {:?} at clock {at}", got[at], pads[at]);
                }
                assert_eq!(back, words, "SM{sm} {fault:?} after {after}: words returned");
                runs += 1;
            }
        }
    }
    println!("{runs} stops over {end} clocks, pads unchanged");
    Ok(())
}

fn none() -> Option<External<'static>> {
    None
}

/// UART at 4 clocks a bit, 3 bytes: every kind of stop, at every clock.
fn uart() -> Case {
    Case {
        program: programs::uart::tx(4),
        clkdiv: 0,
        pins: Pins { out_base: 8, set_base: 8, ..Pins::default() },
        idle: vec![instr!(set(pins, 1))],
        words: vec![0x55, 0x0F, 0xC3],
        feeder: None,
        device: none,
        returned: 0,
        clocks: 400,
    }
}

#[test]
fn uart_goes_on_at_every_clock() -> TestResult {
    survives(&uart(), &[Fault::Retired, Fault::Reset, Fault::Hung, Fault::Reloaded], 1)
}

/// The same stops do break the frame when both copies get them.
#[test]
fn without_a_spare_the_frame_breaks() -> TestResult {
    let runtime = new_runtime()?;
    let case = uart();
    let (pads, _) = run(runtime, &case, &[]);
    for fault in [Fault::Reset, Fault::Hung] {
        let hits = [SPARE, MAIN].map(|sm| Hit { sm, fault, after: 10 });
        let (got, _) = run(runtime, &case, &hits);
        assert!(got != pads, "{fault:?} of both copies");
    }
    Ok(())
}

/// A fractional clock divider: the steps of the copies must fall in the same
/// clocks, long and short ones alike.
#[test]
fn uart_with_a_fractional_divider() -> TestResult {
    let clkdiv = ClockDivider::from_rates(CLOCK_HZ, 4 * 5_333_333).expect("a divider").to_clkdiv();
    assert_ne!(clkdiv >> 16, 0);
    survives(&Case { clkdiv, clocks: 700, ..uart() }, &[Fault::Retired], 1)
}

/// CAN: the line coder of each copy stuffs, counts the CRC and reads the
/// acknowledge slot.
#[test]
fn can_frame_goes_on_at_every_clock() -> TestResult {
    // Start of frame, identifier 0x555, RTR, IDE, r0, DLC 1, data 0x00:
    // stuff bits in the data field.
    let bits: Vec<bool> = [(0, 1), (0x555, 11), (0, 3), (1, 4), (0x00, 8)]
        .iter()
        .flat_map(|&(value, n): &(u32, u32)| (0..n).rev().map(move |i| value >> i & 1 == 1))
        .collect();
    let word = bits.iter().enumerate().fold(0u32, |w, (i, &b)| w | u32::from(b) << (31 - i));
    survives(
        &Case {
            program: programs::can::tx(),
            clkdiv: 0,
            pins: Pins { out_base: 8, set_base: 8, in_base: 12, ..Pins::default() },
            idle: vec![instr!(set(pins, 1))],
            words: vec![bits.len() as u32 - 1, word],
            feeder: None,
            // The bus reads back; nobody acknowledges.
            device: || Some(Box::new(|chip, _| chip.ui_in = chip.ui_in & 0x7F | (chip.uo_out & 1) << 7)),
            returned: 1,
            clocks: 1000,
        },
        &[Fault::Retired, Fault::Hung],
        1,
    )
}

/// SPI master: the clock is the side-set pin, and data comes back.
#[test]
fn spi_transfer_goes_on_at_every_clock() -> TestResult {
    survives(
        &Case {
            program: programs::spi::master(3, 3, 16),
            clkdiv: 1,
            pins: Pins { out_base: 8, side_base: 9, in_base: 12, ..Pins::default() },
            idle: vec![],
            words: vec![0xA5C3_0000, 0x1234_0000],
            feeder: None,
            // MISO is MOSI inverted.
            device: || Some(Box::new(|chip, _| chip.ui_in = chip.ui_in & 0x7F | (!chip.uo_out & 1) << 7)),
            returned: 2,
            clocks: 500,
        },
        &[Fault::Retired, Fault::Reset],
        1,
    )
}

/// I2C controller: open drain (pin directions), a device that acknowledges
/// and stretches the clock, so the copies wait on a pin.
#[test]
fn i2c_write_goes_on_at_every_clock() -> TestResult {
    fn device() -> Option<External<'static>> {
        let (mut falls, mut held, mut scl_was) = (0u32, 0u32, true);
        Some(Box::new(move |chip, _| {
            let master_sda = chip.uio_oe & 1 == 0;
            let master_scl = chip.uio_oe & 2 == 0;
            if scl_was && !master_scl {
                falls += 1;
                if falls % 9 == 0 {
                    held = 60; // stretch
                }
            }
            scl_was = master_scl;
            held = held.saturating_sub(1);
            // The first fall ends the START; the ninth bit is the acknowledge.
            let ack = falls != 0 && falls % 9 == 0;
            let (sda, scl) = (master_sda && !ack, master_scl && held == 0);
            chip.uio_in = u8::from(sda) | u8::from(scl) << 1;
        }))
    }
    use programs::i2c;
    survives(
        &Case {
            program: i2c::controller(2),
            clkdiv: 1,
            pins: Pins { set_base: 0, in_base: 0, ..Pins::default() },
            idle: vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))],
            words: vec![i2c::write(true, 0x84, false), i2c::write(false, 0x3C, true)],
            feeder: None,
            device,
            returned: 2,
            clocks: 1400,
        },
        &[Fault::Retired, Fault::Hung],
        1,
    )
}

/// UART receiver: nothing on the pins, but no byte is lost.
#[test]
fn uart_receiver_goes_on_at_every_clock() -> TestResult {
    let case = Case {
        program: programs::uart::rx(8, 0),
        clkdiv: 0,
        pins: Pins { in_base: 12, jmp_pin: 12, ..Pins::default() },
        idle: vec![],
        words: vec![],
        feeder: None,
        device: || {
            Some(Box::new(move |chip, cycle| {
                let from = START_AT + 100;
                let bits = 0b1_0101_0011_0_1_1100_0101_0_u32; // 0xC5 then 0x53
                let level = cycle < from || bits >> ((cycle - from) / 8).min(31) & 1 == 1 || cycle - from >= 160;
                chip.ui_in = chip.ui_in & 0x7F | u8::from(level) << 7;
            }))
        },
        returned: 2,
        clocks: 400,
    };
    let runtime = new_runtime()?;
    let (_, words) = run(runtime, &case, &[]);
    assert_eq!(words, [0xC500_0000, 0x5300_0000]);
    for sm in [MAIN, SPARE] {
        for after in 0..300 {
            let (_, got) = run(runtime, &case, &[Hit { sm, fault: Fault::Retired, after }]);
            assert_eq!(got, words, "SM{sm} stopped after {after}");
        }
    }
    Ok(())
}

/// 10BASE-T at 60 MHz, one step per clock: a 60-byte frame, 16 words, comes
/// through a third state machine that feeds both copies.
#[test]
fn ethernet_frame_goes_on() -> TestResult {
    let mut words = vec![60 * 8 - 1];
    words.extend((0..15u32).map(|i| i.wrapping_mul(0x9E37_79B9) ^ 0x00C0_FFEE));
    survives(
        &Case {
            program: programs::ethernet::tx(),
            clkdiv: 0,
            pins: Pins { out_base: 8, set_base: 8, ..Pins::default() },
            idle: vec![],
            words,
            feeder: Some(2),
            device: none,
            returned: 0,
            clocks: 3800,
        },
        // 13 shares no factor with the 6 clocks of a bit: the stops fall on
        // every phase of a bit, and all along the frame.
        &[Fault::Retired],
        13,
    )
}

/// Levels of uo[0] while the harness runs.
fn record(h: &mut Harness<'_>) -> Rc<RefCell<Vec<bool>>> {
    let line = Rc::new(RefCell::new(Vec::new()));
    let sink = line.clone();
    h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push(chip.uo_out & 1 == 1)));
    line
}

/// Reads bytes with `data_bits` bits and one stop bit, `bit` clocks per bit,
/// every edge checked against the ideal clock of its frame.
fn uart_read(line: &[bool], bit: usize, data_bits: usize) -> Vec<u32> {
    let mut frames = Vec::new();
    let mut i = 1;
    while i < line.len() {
        if !line[i - 1] || line[i] {
            i += 1;
            continue;
        }
        let level = |n: usize| {
            let cell = &line[i + n * bit..i + (n + 1) * bit];
            assert!(cell.iter().all(|&l| l == cell[0]), "bit {n} of the frame at {i} is cut");
            cell[0]
        };
        assert!(!level(0) && level(data_bits + 1), "start and stop bits of the frame at {i}");
        frames.push((0..data_bits).fold(0, |v, n| v | u32::from(level(n + 1)) << n));
        i += (data_bits + 1) * bit + 1;
    }
    frames
}

const TX: Pins = Pins { out_base: 8, set_base: 8, side_base: 0, in_base: 0, jmp_pin: 0 };

/// The main copy hangs during a long message. The host sees it from one
/// read of FSTAT, retires it, and the message has no gap and no wrong bit.
#[test]
fn a_hung_copy_is_found_and_retired() -> TestResult {
    let mut h = Harness::new(new_runtime()?.create_model::<Chip>(&model_config())?);
    h.set_quad(true);
    let program = programs::uart::tx(16);
    let mut pair = Pair::new(MAIN, SPARE).fed_by(3);
    pair.load(&mut h, &program, 1, TX, &[instr!(set(pins, 1))]);
    let line = record(&mut h);
    pair.start(&mut h);
    let text: Vec<u32> = (0..60u32).map(|i| i * 37 & 0xFF).collect();
    pair.put(&mut h, &text[..20])?;
    assert!(pair.in_step(&mut h));
    h.write(reg::exec(MAIN), 0x2060); // a `wait` that never ends
    let mut polls = 0;
    while pair.in_step(&mut h) {
        h.ticks(100);
        polls += 1;
        assert!(polls < 200, "the hang does not show");
    }
    pair.retire(&mut h, MAIN);
    pair.put(&mut h, &text[20..])?;
    pair.wait_idle(&mut h)?;
    let line = line.borrow();
    assert_eq!(uart_read(&line, 32, 8), text);
    // Back to back: no byte waited for the host.
    let first = line.windows(2).position(|w| w[0] && !w[1]).expect("a start bit") + 1;
    let last = line.iter().rposition(|&l| !l).expect("a low bit");
    assert!(last - first < text.len() * 10 * 32, "a gap in the message");
    Ok(())
}

/// The retired copy is loaded again while the other one sends, comes back in
/// step, and takes over in its turn when that one stops.
#[test]
fn a_retired_copy_comes_back() -> TestResult {
    for feeder in [None, Some(2)] {
        let mut h = Harness::new(new_runtime()?.create_model::<Chip>(&model_config())?);
        h.set_quad(true);
        let program = programs::uart::tx(8);
        let clkdiv = 0x0055_0002; // a fraction, so that the phase matters
        let mut pair = Pair::new(MAIN, SPARE);
        if let Some(sm) = feeder {
            pair = pair.fed_by(sm);
        }
        pair.load(&mut h, &program, clkdiv, TX, &[instr!(set(pins, 1))]);
        let line = record(&mut h);
        pair.start(&mut h);
        let mut sent = Vec::new();
        for round in 0..6u32 {
            let words: Vec<u32> = (0..6).map(|i| (round * 41 + i * 29) & 0xFF).collect();
            pair.put(&mut h, &words)?;
            sent.extend(words);
            // In the middle of the message, each copy in turn.
            h.ticks(500 + 37 * round as usize);
            assert!(pair.in_step(&mut h));
            pair.retire(&mut h, if round % 2 == 0 { MAIN } else { SPARE });
            pair.rejoin(&mut h, &program, clkdiv, TX)?;
            assert!(pair.in_step(&mut h));
        }
        pair.wait_idle(&mut h)?;
        // 26.65625 clocks a bit: sample the middles.
        let line = line.borrow();
        let mut got = Vec::new();
        let mut i = 1;
        while let Some(edge) = (i..line.len()).find(|&k| line[k - 1] && !line[k]) {
            let at = |n: usize| line[edge + ((2 * n + 1) * 853 / 64)];
            assert!(!at(0) && at(9));
            got.push((0..8).fold(0, |v, n| v | u32::from(at(n + 1)) << n));
            i = edge + 9 * 853 / 32 + 13;
        }
        assert_eq!(got, sent, "feeder {feeder:?}");
    }
    Ok(())
}

/// The program changes between two frames, from 8 to 9 data bits at another
/// rate, while the link is in use: the last old frame and the first new one
/// are both whole.
#[test]
fn the_program_changes_without_a_pause() -> TestResult {
    let mut h = Harness::new(new_runtime()?.create_model::<Chip>(&model_config())?);
    h.set_quad(true);
    let (old, new) = (programs::uart::tx(8), programs::uart::tx_frame(16, 9, 1));
    let mut pair = Pair::new(MAIN, SPARE);
    pair.load(&mut h, &old, 3, TX, &[instr!(set(pins, 1))]);
    let line = record(&mut h);
    pair.start(&mut h);
    pair.put(&mut h, &[0xA5, 0x3C, 0x0F])?;
    // Everything but the change itself happens while the old one sends.
    pair.retire(&mut h, SPARE);
    pair.replace(&mut h, &new, 0, TX)?;
    let changed = line.borrow().len();
    pair.put(&mut h, &[0x155, 0x0C3])?;
    pair.rejoin(&mut h, &new, 0, TX)?;
    pair.put(&mut h, &[0x1F0])?;
    pair.wait_idle(&mut h)?;
    let line = line.borrow();
    assert_eq!(uart_read(&line[..changed], 32, 8), [0xA5, 0x3C, 0x0F]);
    assert_eq!(uart_read(&line[changed..], 16, 9), [0x155, 0x0C3, 0x1F0]);
    Ok(())
}

/// The other two state machines do not notice: SM3 sends its own message
/// while the pair is loaded, stopped and put back.
#[test]
fn other_state_machines_run_on() -> TestResult {
    let mut h = Harness::new(new_runtime()?.create_model::<Chip>(&model_config())?);
    h.set_quad(true);
    let program = programs::uart::tx(8);
    let mut pair = Pair::new(MAIN, SPARE);
    h.load_into(0b1000, &program);
    h.configure(3, &program, SmSetup { clkdiv: 9, pins: Pins { out_base: 9, set_base: 9, ..Pins::default() } });
    h.exec(3, instr!(set(pins, 1)));
    let line = Rc::new(RefCell::new(Vec::new()));
    let sink = line.clone();
    h.ticks(20);
    h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push(chip.uo_out & 2 == 2)));
    h.enable(0b1000);
    let text = [0x11, 0xEE, 0x5A, 0x00, 0xFF, 0x81];
    h.write_burst(reg::txf(3), &text);
    pair.load(&mut h, &program, 0, TX, &[instr!(set(pins, 1))]);
    pair.start(&mut h);
    pair.put(&mut h, &[1, 2, 3])?;
    pair.retire(&mut h, MAIN);
    pair.rejoin(&mut h, &program, 0, TX)?;
    h.ticks(5000);
    assert_eq!(uart_read(&line.borrow(), 80, 8), text);
    Ok(())
}
