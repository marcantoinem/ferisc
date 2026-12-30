//! The shared clock on the whole chip: `time`, `wait(deadline())`, the late
//! flags of FDEBUG and the TIME register.

use ferisc::code;
use ferisc::config::Pins;
use ferisc_test::Chip;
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

/// Pulses its pin at each deadline the host queues: high two cycles after
/// the clock reads the deadline (the step after the wait, then the pad
/// register), for two cycles.
fn pulse_at() -> ferisc::Program {
    code! {
        set_count = 1;
        loop {
            pull();
            y = osr;
            wait(deadline());
            set(pins, 1).delay(1);
            set(pins, 0);
        }
    }
}

/// Stamps every rising edge of its IN pin.
fn stamp() -> ferisc::Program {
    code! {
        loop {
            wait(pin(0) == 0);
            wait(pin(0) == 1);
            isr = time;
            push();
        }
    }
}

/// Rising edges of GPIO outputs 8 to 11, as (cycle, pin).
type Edges = Rc<RefCell<Vec<(u64, u32)>>>;

fn watch(h: &mut Harness<'_>) -> Edges {
    let edges: Edges = Rc::default();
    let (seen, mut last) = (edges.clone(), 0u8);
    h.monitor = Some(Box::new(move |chip, cycle| {
        let now = chip.uo_out & 0x0F;
        for pin in (0..4).filter(|p| (now & !last) >> p & 1 == 1) {
            seen.borrow_mut().push((cycle, pin));
        }
        last = now;
    }));
    edges
}

#[test]
fn the_host_reads_the_clock() -> TestResult {
    with_chip(|mut h| {
        let (c0, t0) = (h.cycle, h.read(reg::TIME));
        for n in [0, 1, 7, 1000, 12345] {
            let (c, before) = (h.cycle, h.read(reg::TIME));
            assert_eq!(u64::from(before - t0), c - c0, "every read takes as long");
            h.ticks(n);
        }
    })
}

/// Four state machines, four deadlines queued in any order of the machines:
/// each pin rises in exactly the cycle asked for, two of them in the same
/// one.
#[test]
fn four_state_machines_meet_their_deadlines_to_the_cycle() -> TestResult {
    with_chip(|mut h| {
        let program = pulse_at();
        h.load(&program);
        for sm in 0..4 {
            let pins = Pins { set_base: 8 + sm, ..Pins::default() };
            h.configure(sm, &program, SmSetup { clkdiv: 0, pins });
        }
        let edges = watch(&mut h);
        h.restart(0b1111, 0b1111);
        let base = h.read(reg::TIME) + 2000;
        let plan = [(3u8, 0u32), (0, 5), (1, 5), (2, 6), (0, 11), (3, 1000), (1, 1001), (2, 1001), (0, 1001)];
        for (sm, at) in plan {
            h.write(reg::txf(sm), base + at);
        }
        h.ticks(5000);
        h.monitor = None;
        let edges = edges.borrow();
        let mut want: Vec<(u64, u32)> = plan.iter().map(|&(sm, at)| (u64::from(at), u32::from(sm))).collect();
        want.sort();
        let first = edges[0].0;
        let got: Vec<(u64, u32)> = edges.iter().map(|&(c, pin)| (c - first, pin)).collect();
        assert_eq!(got, want);
        assert_eq!(h.read(reg::FDEBUG) & 0xF0, 0, "nobody was late");
    })
}

/// A deadline already passed goes out at once and says so, for that state
/// machine only; the host clears the flag.
#[test]
fn a_missed_deadline_raises_the_late_flag() -> TestResult {
    with_chip(|mut h| {
        let program = pulse_at();
        h.load(&program);
        for sm in 0..4 {
            let pins = Pins { set_base: 8 + sm, ..Pins::default() };
            h.configure(sm, &program, SmSetup { clkdiv: 0, pins });
        }
        h.restart(0b1111, 0b1111);
        let now = h.read(reg::TIME);
        h.write(reg::txf(1), now + 2000);
        h.write(reg::txf(2), now.wrapping_sub(10));
        h.ticks(3000);
        assert_eq!(h.read(reg::FDEBUG) & 0xF0, 0x40, "only state machine 2 was late");
        h.write(reg::FDEBUG, 0x40);
        assert_eq!(h.read(reg::FDEBUG) & 0xF0, 0);
        // Two deadlines closer than the program's loop: the second is late.
        let now = h.read(reg::TIME);
        h.write_burst(reg::txf(3), &[now + 2000, now + 2001]);
        h.ticks(3000);
        assert_eq!(h.read(reg::FDEBUG) & 0xF0, 0x80);
    })
}

/// Stopped by the host while it waits, and started again after the
/// deadline: the flag says that the pulse is late.
#[test]
fn a_wait_stopped_over_its_deadline_is_flagged() -> TestResult {
    with_chip(|mut h| {
        let program = pulse_at();
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        h.restart(0b0001, 0b0001);
        let now = h.read(reg::TIME);
        h.write(reg::txf(0), now + 2000);
        h.ticks(200);
        h.enable(0);
        h.ticks(3000);
        assert_eq!(h.read(reg::FDEBUG) & 0xF0, 0);
        h.enable(1);
        h.ticks(20);
        assert_eq!(h.read(reg::FDEBUG) & 0xF0, 0x10);
    })
}

/// State machines 0 and 1 make edges at set times and 2 and 3 stamp them:
/// the stamps are on the clock the deadlines were given in, a fixed
/// delay later (pad register, two input flops, the steps of the program).
#[test]
fn stamps_and_deadlines_share_one_clock() -> TestResult {
    with_chip(|mut h| {
        let (out, input) = (pulse_at(), stamp());
        h.load_into(0b0011, &out);
        h.load_into(0b1100, &input);
        for sm in 0..2 {
            let pins = Pins { set_base: 8 + sm, ..Pins::default() };
            h.configure(sm, &out, SmSetup { clkdiv: 0, pins });
            let pins = Pins { in_base: 8 + sm, ..Pins::default() };
            h.configure(2 + sm, &input, SmSetup { clkdiv: 0, pins });
        }
        // GPIO outputs 8 and 9 looped back to GPIO inputs 8 and 9.
        h.external = Some(Box::new(|chip, _| {
            chip.ui_in = chip.ui_in & !0x18 | (chip.uo_out & 3) << 3;
        }));
        h.restart(0b1111, 0b1111);
        let base = h.read(reg::TIME) + 3000;
        let plan = [[0u32, 100, 107, 900], [3, 100, 333, 901]];
        for (sm, times) in plan.iter().enumerate() {
            let words: Vec<u32> = times.iter().map(|t| base + t).collect();
            h.write_burst(reg::txf(sm as u8), &words);
        }
        h.ticks(6000);
        let mut delays = Vec::new();
        for (sm, times) in plan.iter().enumerate() {
            for (t, stamp) in times.iter().zip(h.read_burst(reg::rxf(2 + sm as u8), 4)) {
                delays.push(stamp.wrapping_sub(base + t));
            }
        }
        assert!(delays.iter().all(|&d| d == delays[0] && d < 10), "{delays:?}");
        assert_eq!(h.read(reg::FDEBUG) & 0xF0, 0);
    })
}

// The library programs of `ferisc::programs::timed` ------------------------

use ferisc::programs::{timed, uart};

/// GPIO outputs 8 to 11 looped back to GPIO inputs 8 to 11 (`ui_in` bits 3
/// to 6).
fn loop_back(h: &mut Harness<'_>) {
    h.external = Some(Box::new(|chip, _| {
        chip.ui_in = chip.ui_in & !0x78 | (chip.uo_out & 0x0F) << 3;
    }));
}

/// Reads every word of RX FIFO `sm`.
fn drain(h: &mut Harness<'_>, sm: u8) -> Vec<u32> {
    let mut words = Vec::new();
    while h.read(reg::FSTAT) >> (8 + sm) & 1 == 0 {
        words.push(h.read(reg::rxf(sm)));
    }
    words
}

/// Runs `cycles` cycles, reading RX FIFO `sm` as it goes (it holds 8 words).
fn run_draining(h: &mut Harness<'_>, cycles: usize, sm: u8) -> Vec<u32> {
    let mut words = Vec::new();
    for _ in 0..cycles / 100 {
        h.ticks(100);
        words.extend(drain(h, sm));
    }
    words
}

/// `stamp_edges`: the differences between timestamps are the differences
/// between the edges, to the cycle, down to pulses of 3 cycles.
#[test]
fn stamp_edges_times_every_edge_to_the_cycle() -> TestResult {
    with_chip(|mut h| {
        let program = timed::stamp_edges();
        h.load_into(0b0001, &program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { in_base: 8, ..Pins::default() } });
        h.enable(0b0001);
        h.ticks(20);
        // Edges at these cycles from `start`, rising first.
        let edges = [100u64, 103, 200, 207, 1000, 1013, 1016, 5000];
        let start = h.cycle;
        h.external = Some(Box::new(move |chip, cycle| {
            let high = edges.iter().filter(|&&e| cycle >= start + e).count() % 2 == 1;
            chip.ui_in = if high { chip.ui_in | 1 << 3 } else { chip.ui_in & !(1 << 3) };
        }));
        h.ticks(6000);
        let stamps = drain(&mut h, 0);
        assert_eq!(stamps.len(), edges.len(), "{stamps:?}");
        for k in 1..edges.len() {
            assert_eq!(u64::from(stamps[k].wrapping_sub(stamps[0])), edges[k] - edges[0], "edge {k}: {stamps:?}");
        }
    })
}

/// `pulse_at` on three state machines, `stamp_edges` on the fourth: every
/// pulse rises the same fixed delay after its time, lasts its width, and
/// pulses given the same time on two machines rise in the same cycle.
#[test]
fn pulse_at_fires_at_the_time_given() -> TestResult {
    with_chip(|mut h| {
        let pulse = timed::pulse_at(3);
        let stamp = timed::stamp_edges();
        h.load_into(0b0001, &pulse);
        h.load_into(0b0010, &stamp);
        h.configure(0, &pulse, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        h.configure(1, &stamp, SmSetup { clkdiv: 0, pins: Pins { in_base: 8, ..Pins::default() } });
        loop_back(&mut h);
        h.enable(0b0011);
        let base = h.read(reg::TIME) + 2000;
        let times = [0u32, 50, 60, 777, 40_000];
        for t in times {
            h.write(reg::txf(0), base + t);
        }
        let stamps = run_draining(&mut h, 45_000, 1);
        assert_eq!(stamps.len(), 2 * times.len(), "{stamps:?}");
        let delay = stamps[0].wrapping_sub(base);
        assert!(delay < 10, "{delay}");
        for (k, t) in times.iter().enumerate() {
            assert_eq!(stamps[2 * k].wrapping_sub(base + t), delay, "rise {k}");
            assert_eq!(stamps[2 * k + 1].wrapping_sub(stamps[2 * k]), 3, "width {k}");
        }
        assert_eq!(h.read(reg::FDEBUG) & 0xF0, 0, "none late");
        // A time already past: the pulse goes out at once, flagged late.
        let past = h.read(reg::TIME).wrapping_sub(100);
        h.write(reg::txf(0), past);
        h.ticks(200);
        assert_eq!(drain(&mut h, 1).len(), 2);
        assert_eq!(h.read(reg::FDEBUG) & 0xF0, 0x10);
    })
}

/// `pins_at`: four pins take their values at the times given, and keep
/// them; two state machines, same times, change their pins in the same
/// cycle.
#[test]
fn pins_at_sets_pins_on_a_schedule() -> TestResult {
    with_chip(|mut h| {
        let program = timed::pins_at(2);
        h.load_into(0b0011, &program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, ..Pins::default() } });
        h.configure(1, &program, SmSetup { clkdiv: 0, pins: Pins { out_base: 10, ..Pins::default() } });
        for sm in 0..2 {
            h.exec(sm, ferisc::instr!(set(pindirs, 3)));
        }
        let changes: Rc<RefCell<Vec<(u64, u8)>>> = Rc::default();
        let (seen, mut last) = (changes.clone(), 0u8);
        h.monitor = Some(Box::new(move |chip, cycle| {
            let now = chip.uo_out & 0x0F;
            if now != last {
                seen.borrow_mut().push((cycle, now));
                last = now;
            }
        }));
        h.enable(0b0011);
        let base = h.read(reg::TIME) + 2000;
        // (time, SM0 pins, SM1 pins)
        let plan = [(0u32, 0b01u32, 0b10u32), (7, 0b11, 0b00), (14, 0b00, 0b11), (300, 0b10, 0b01)];
        for &(t, a, b) in &plan {
            h.write_burst(reg::txf(0), &[base + t, a]);
            h.write_burst(reg::txf(1), &[base + t, b]);
        }
        h.ticks(3000);
        h.monitor = None;
        let changes = changes.borrow();
        let want: Vec<(u64, u8)> = plan.iter().map(|&(t, a, b)| (u64::from(t), (a | b << 2) as u8)).collect();
        let first = changes[0].0;
        let got: Vec<(u64, u8)> = changes.iter().map(|&(c, v)| (c - first, v)).collect();
        assert_eq!(got, want);
        assert_eq!(h.read(reg::FDEBUG) & 0xF0, 0);
    })
}

/// `uart_tx_at`: each byte starts at its time, read back by `uart::rx`
/// and timed by `stamp_edges` on the same pin, at full rate (8 steps per
/// bit, CLKDIV 0) to the cycle and at 1 Mbaud with a fractional divider
/// within one step.
#[test]
fn uart_tx_at_starts_each_byte_at_its_time() -> TestResult {
    for (clkdiv, step_hz) in [(true, 0u64), (false, uart::step_hz(1_000_000, 8))] {
        with_chip(|mut h| {
            let tx = timed::uart_tx_at(8);
            let rx = uart::rx(8, 0);
            let stamp = timed::stamp_edges();
            h.load_into(0b0001, &tx);
            h.load_into(0b0010, &rx);
            h.load_into(0b0100, &stamp);
            let out = Pins { out_base: 8, set_base: 8, ..Pins::default() };
            let input = Pins { in_base: 8, jmp_pin: 8, ..Pins::default() };
            if clkdiv {
                h.configure(0, &tx, SmSetup { clkdiv: 0, pins: out });
                h.configure(1, &rx, SmSetup { clkdiv: 0, pins: input });
            } else {
                h.configure_at(0, &tx, step_hz, out);
                h.configure_at(1, &rx, step_hz, input);
            }
            h.configure(2, &stamp, SmSetup { clkdiv: 0, pins: input });
            h.exec(0, ferisc::instr!(set(pins, 1)));
            h.exec(0, ferisc::instr!(set(pindirs, 1)));
            loop_back(&mut h);
            h.enable(0b0111);
            h.ticks(50);
            let base = h.read(reg::TIME) + 3000;
            let plan = [(0u32, 0x55u32), (2000, 0xA3), (2001 + 1000, 0x0F)];
            for &(t, byte) in &plan {
                h.write_burst(reg::txf(0), &[base + t, byte]);
            }
            let mut bytes = Vec::new();
            let mut stamps = Vec::new();
            for _ in 0..80 {
                h.ticks(100);
                bytes.extend(drain(&mut h, 1).iter().map(|w| w >> 24));
                stamps.extend(drain(&mut h, 2));
            }
            assert_eq!(bytes, plan.iter().map(|p| p.1).collect::<Vec<_>>());
            // Falling edges are the odd words (the first word is the line
            // already high); the first of each byte is its start bit.
            let falls: Vec<u32> = stamps.iter().skip(1).step_by(2).copied().collect();
            let starts: Vec<u32> = plan
                .iter()
                .map(|&(t, _)| *falls.iter().find(|&&f| f.wrapping_sub(base + t) < 1 << 31).unwrap())
                .collect();
            let delays: Vec<u32> = plan.iter().zip(&starts).map(|(&(t, _), s)| s.wrapping_sub(base + t)).collect();
            if clkdiv {
                assert!(delays.iter().all(|&d| d == delays[0] && d < 10), "{delays:?}");
            } else {
                // Within one step (7.5 cycles) of the same delay.
                let (lo, hi) = (*delays.iter().min().unwrap(), *delays.iter().max().unwrap());
                assert!(hi - lo <= 8 && hi < 20, "{delays:?}");
            }
            assert_eq!(h.read(reg::FDEBUG) & 0xF0, 0);
        })?;
    }
    Ok(())
}
