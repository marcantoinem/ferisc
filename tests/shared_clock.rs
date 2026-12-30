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
