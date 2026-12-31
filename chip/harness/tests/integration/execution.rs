//! `EXEC`, IRQ flags, the clock divider and restarts.

use crate::bench::*;

#[test]
fn exec_drives_pins() -> TestResult {
    // Only the SET group matters: the instructions go through EXEC.
    let set_group = |count: u8, base: u8| {
        let program = code! { set_count = count; nop(); };
        (
            program,
            SmSetup {
                pins: Pins {
                    set_base: base,
                    ..Pins::default()
                },
                ..SmSetup::default()
            },
        )
    };
    Harness::with_chip(|mut h| {
        let (program, setup) = set_group(3, 2);
        h.configure(0, &program, setup);
        h.exec(0, instr!(set(pindirs, 0b101)));
        assert_eq!(h.uio_oe(), 0b1_0100);
        h.exec(0, instr!(set(pins, 0b111)));
        assert_eq!(h.uio_out(), 0b1_1100);
        // GPIO 8 to 14 are the dedicated outputs.
        let (program, setup) = set_group(5, 12);
        h.configure(0, &program, setup);
        h.exec(0, instr!(set(pins, 0b10011)));
        // Bits wrap modulo 16: GPIO 12, 13, 14, 15, 0.
        assert_eq!(h.uo(), 0b011_0000);
        assert_eq!(h.uio_out() & 1, 1);
        assert_eq!(h.read(Reg::PADOUT) & 0xFFFF, 0b0011_0000_0001_1101);
    })
}

#[test]
fn jmp_on_an_irq_flag() -> TestResult {
    // Every turn checks IRQ flag 3 and pushes a word when it was set. (No
    // `mov isr` in the loop: its destination field reads like the `pin`
    // condition of a jump, and must not clear the flag either.)
    let program = code! {
        jmp_irq = 3;
        x = !null;
        loop {
            if jmp_pin() {
                shift_in(x, 32);
                push();
            }
        }
    };
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(
            2,
            &program,
            SmSetup {
                pins: Pins {
                    jmp_pin: 9,
                    ..Pins::default()
                },
                ..SmSetup::default()
            },
        );
        h.enable(0b100);
        h.ticks(20);
        assert_eq!(h.read(Reg::FSTAT) & 1 << 10, 1 << 10, "no event yet");
        h.write(Reg::IRQ_FORCE, 1 << 3);
        h.ticks(20);
        assert_eq!(h.read(Reg::IRQ), 0, "the taken jump cleared the flag");
        assert_eq!(h.read(Reg::rxf(2)), u32::MAX, "one event");
        assert_eq!(h.read(Reg::FSTAT) & 1 << 10, 1 << 10, "only one");
        h.write(Reg::IRQ_FORCE, 1 << 2);
        h.ticks(20);
        assert_eq!(h.read(Reg::IRQ), 1 << 2, "another flag is left alone");
        assert_eq!(h.read(Reg::FSTAT) & 1 << 10, 1 << 10, "and does not jump");
    })
}

#[test]
fn irq_handshake_between_machines() -> TestResult {
    // SM0 waits for IRQ 1, then sets pin GPIO 8. SM1 delays, then raises IRQ 1.
    let waiter = code! {
        set_count = 1;
        wait(irq(1));
        set(pins, 1);
        loop {}
    };
    let raiser = code! {
        x = 20;
        for _ in 0..=x {}
        irq_set(1);
        loop {}
    };
    Harness::with_chip(|mut h| {
        // The raiser goes right after the waiter in instruction memory.
        let offset = waiter.len() as u8;
        let raiser = raiser.relocated_by_words(offset);
        h.load(&waiter);
        h.load(&raiser);
        h.configure(
            0,
            &waiter,
            SmSetup {
                pins: Pins {
                    set_base: 8,
                    ..Pins::default()
                },
                ..SmSetup::default()
            },
        );
        // SM1 starts at its own code.
        h.exec(1, u16::from(offset)); // jmp offset
        h.enable(0b11);
        h.ticks(10);
        assert_eq!(h.uo() & 1, 0, "SM0 still waiting");
        h.ticks(40);
        assert_eq!(h.uo() & 1, 1, "SM0 released by SM1's IRQ");
        assert_eq!(h.read(Reg::IRQ) & 2, 0, "wait 1 irq clears the flag");
        assert_eq!(h.read(Reg::pc(0)), 2);
        assert_eq!(h.read(Reg::pc(1)), u32::from(offset) + 3);
    })
}

/// One step high, one step low (and the jump back, if the loop needs one).
#[program(set_count = 1)]
fn square_wave() {
    loop {
        set(pins, 1);
        set(pins, 0);
    }
}

/// Cycles at which SET pin 0 (GPIO 8) rises while SM0 runs `square_wave`
/// for `cycles` cycles with the divider `clkdiv` + `frac` / 256.
fn rising_edges(
    clkdiv: u16,
    frac: u8,
    cycles: usize,
) -> Result<Vec<u64>, Box<dyn std::error::Error>> {
    let edges = Rc::new(RefCell::new(Vec::new()));
    let log = edges.clone();
    Harness::with_chip(|mut h| {
        let program = square_wave();
        h.load(&program);
        let pins = Pins {
            set_base: 8,
            ..Pins::default()
        };
        h.configure(0, &program, SmSetup { clkdiv, pins });
        h.set_clkdiv(0, clkdiv, frac);
        let mut last = 0;
        h.set_monitor(move |chip, cycle| {
            let level = chip.uo_out & 1;
            if level == 1 && last == 0 {
                log.borrow_mut().push(cycle);
            }
            last = level;
        });
        h.enable(1);
        h.ticks(cycles);
    })?;
    Ok(edges.take())
}

#[test]
fn fractional_clock_divider() -> TestResult {
    for clkdiv in [0u16, 1, 4] {
        // Without a fraction every step takes clkdiv + 1 cycles, as before.
        let edges = rising_edges(clkdiv, 0, 600)?;
        let gaps: Vec<u64> = edges.windows(2).map(|w| w[1] - w[0]).collect();
        let steps = gaps[0] / (u64::from(clkdiv) + 1);
        assert!(gaps.iter().all(|&g| g == gaps[0]), "clkdiv {clkdiv}: {gaps:?}");
        assert_eq!(gaps[0], steps * (u64::from(clkdiv) + 1));

        for frac in [1u8, 0x40, 0x80, 0xC5, 0xFF] {
            // 256 loops: the fraction adds up to exactly `frac` cycles per
            // 256 steps, so the time they take is exact.
            let period = 256 * (u64::from(clkdiv) + 1) + u64::from(frac); // in 1/256 cycle
            let cycles = (300 * steps * period / 256 + 200) as usize;
            let edges = rising_edges(clkdiv, frac, cycles)?;
            assert!(edges.len() > 257, "clkdiv {clkdiv} frac {frac}: {} edges", edges.len());
            for start in [0, 7, 40] {
                assert_eq!(
                    edges[start + 256] - edges[start],
                    steps * period,
                    "clkdiv {clkdiv} frac {frac:#x}: 256 loops from loop {start}"
                );
            }
            // And each loop is as close to the average as whole cycles allow.
            let low = steps * period / 256;
            for w in edges.windows(2) {
                let gap = w[1] - w[0];
                assert!(
                    gap == low || gap == low + 1,
                    "clkdiv {clkdiv} frac {frac:#x}: a loop of {gap} cycles, average {}",
                    steps as f64 * period as f64 / 256.0
                );
            }
        }
    }

    // The register value for a step rate, rounded to 1/256 cycle: I2S at
    // 48 kHz with 64 bits per frame and 2 steps per bit from 60 MHz is
    // 6.144 MHz, 9.765625 cycles per step.
    let value = ferisc::ClockDivider::from_rates(60_000_000, 6_144_000).unwrap();
    assert_eq!(value.to_clkdiv(), 8 | 196 << 16);
    Ok(())
}

#[test]
fn restart_clears_the_registers() -> TestResult {
    // A CRC that keeps all 32 bits, so a load of ones stays ones.
    let program = code! {
        coder(crc32);
        loop {}
    };
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        let read_back = |h: &mut Harness<'_>| {
            let mut words = Vec::new();
            for statement in [instr!(isr = x), instr!(isr = y), instr!(isr = crc)] {
                h.exec(0, statement);
                h.exec(0, instr!(push()));
                words.push(h.read(Reg::rxf(0)));
            }
            words
        };
        h.exec(0, instr!(x = !null));
        h.exec(0, instr!(y = !null));
        h.exec(0, instr!(crc = !null));
        assert_eq!(read_back(&mut h), [u32::MAX; 3], "X, Y and CRC loaded");
        h.exec(0, instr!(x = !null));
        h.exec(0, instr!(y = !null));
        h.exec(0, instr!(crc = !null));
        h.restart(1, 0);
        h.ticks(4);
        assert_eq!(read_back(&mut h), [0; 3], "X, Y and CRC after a restart");
    })
}
