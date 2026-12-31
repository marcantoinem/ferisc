//! The `wait_timeout` option.

use crate::bench::*;

/// Raises SET pin 0 for the time of a `wait(irq(2))` bounded by `limit`,
/// then pushes what is left of X.
#[program(set_count = 1, wait_timeout)]
fn timed_wait(limit: u8) {
    x = limit;
    set(pins, 1);
    wait(irq(2));
    set(pins, 0);
    isr = x;
    push();
    loop {}
}

/// Runs `program` on SM0 (SET pin on GPIO 8) with `clkdiv`, calls `during`
/// once it is enabled, and returns the cycles the pin spent high.
fn run_timed(
    program: &Program,
    clkdiv: u16,
    during: impl FnOnce(&mut Harness<'_>),
) -> Result<u32, Box<dyn std::error::Error>> {
    let high = Rc::new(RefCell::new(0u32));
    let counter = high.clone();
    Harness::with_chip(|mut h| {
        h.load(program);
        let pins = Pins {
            set_base: 8,
            ..Pins::default()
        };
        h.configure(0, program, SmSetup { clkdiv, pins });
        h.set_external(move |chip, _| {
            if chip.uo_out & 1 == 1 {
                *counter.borrow_mut() += 1;
            }
        });
        h.enable(1);
        during(&mut h);
    })?;
    let cycles = *high.borrow();
    Ok(cycles)
}

#[test]
fn wait_timeout_counts_steps() -> TestResult {
    // No event: each wait gives up after exactly X steps of waiting.
    let mut high = Vec::new();
    for limit in [0u8, 1, 5, 17, 31] {
        let program = timed_wait(limit);
        assert!(program.config.wait_timeout);
        assert_eq!(program.registers(0, Pins::default()).execctrl >> 21 & 1, 1);
        high.push(run_timed(&program, 0, |h| {
            h.ticks(100);
            assert_eq!(h.read(Reg::rxf(0)), 0, "X is 0 after a timeout");
            assert_eq!(h.read(Reg::FSTAT) & 1 << 8, 1 << 8, "a single push");
            assert_eq!(h.uo() & 1, 0, "the program went on");
        })?);
    }
    let extra: Vec<u32> = high.iter().map(|&cycles| cycles - high[0]).collect();
    assert_eq!(
        extra,
        [0, 1, 5, 17, 31],
        "one more step per count of X (pin high {high:?})"
    );

    // The same with a step every 4 cycles.
    let slow: Vec<u32> = [0u8, 10]
        .into_iter()
        .map(|limit| run_timed(&timed_wait(limit), 3, |h| h.ticks(200)))
        .collect::<Result<_, _>>()?;
    assert_eq!(slow[1] - slow[0], 40, "X counts steps, not cycles");
    Ok(())
}

#[test]
fn wait_timeout_event_in_time() -> TestResult {
    // One step every 100 cycles: the event comes long before X runs out.
    run_timed(&timed_wait(30), 99, |h| {
        h.ticks(500);
        assert_eq!(h.uo() & 1, 1, "waiting");
        assert_eq!(h.read(Reg::FSTAT) & 1 << 8, 1 << 8, "nothing pushed yet");
        h.write(Reg::IRQ_FORCE, 1 << 2);
        h.ticks(400);
        assert_eq!(h.uo() & 1, 0, "the event ended the wait");
        assert_eq!(h.read(Reg::IRQ), 0, "and was consumed");
        let left = h.read(Reg::rxf(0));
        assert!(
            (1..30).contains(&left),
            "X counted the steps waited, and is not 0: {left}"
        );
    })?;
    Ok(())
}

#[test]
fn wait_timeout_keeps_a_late_event() -> TestResult {
    // X = 0 ends the wait at once, even with the event there: the program
    // sees a timeout, and the flag stays for the next wait.
    run_timed(&timed_wait(0), 0, |h| {
        h.ticks(100);
        assert_eq!(h.read(Reg::rxf(0)), 0);
    })?;
    let program = timed_wait(0);
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(
            0,
            &program,
            SmSetup {
                pins: Pins {
                    set_base: 8,
                    ..Pins::default()
                },
                ..SmSetup::default()
            },
        );
        h.write(Reg::IRQ_FORCE, 1 << 2);
        h.enable(1);
        h.ticks(50);
        assert_eq!(h.read(Reg::rxf(0)), 0, "a timeout");
        assert_eq!(h.read(Reg::IRQ), 1 << 2, "the event is still there");
    })
}

#[test]
fn wait_without_timeout_leaves_x_alone() -> TestResult {
    // The same program without the option: the wait stalls for good, and X
    // keeps its value.
    let mut program = timed_wait(20);
    program.config.wait_timeout = false;
    run_timed(&program, 0, |h| {
        h.ticks(2000);
        assert_eq!(h.uo() & 1, 1, "still waiting");
        assert_eq!(h.read(Reg::pc(0)), 2);
        h.write(Reg::IRQ_FORCE, 1 << 2);
        h.ticks(50);
        assert_eq!(h.read(Reg::rxf(0)), 20, "X untouched");
    })?;
    Ok(())
}
