//! Whole-chip tests: every test talks to ferisc only through its pads and the
//! host SPI protocol, exactly as the demo board's RP2350 would.

use ferisc::config::Pins;
use ferisc::{Program, code, instr, program, programs};
use ferisc_test::Chip;
use ferisc_test::harness::{FIFO_DEPTHS, Harness, ID_VALUE, SPI_CS_HIGH, SmSetup, SpiTiming, reg};
use marlin::{
    spade::prelude::*,
    verilator::tracing::{TraceFile, Waveform},
};
use std::cell::RefCell;
use std::rc::Rc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn with_chip(f: impl FnOnce(Harness<'_>)) -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    f(Harness::new(chip));
    Ok(())
}

/// Echo: pull a word, push it back.
fn echo() -> Program {
    code! {
        pull();
        isr = osr;
        push();
    }
}

#[test]
fn reset_state_and_id() -> TestResult {
    with_chip(|mut h| {
        assert_eq!(h.uio_oe(), 0, "all bidirectional pins start as inputs");
        assert_eq!(h.uio_out(), 0);
        assert_eq!(h.uo(), 0);
        assert_eq!(h.read(reg::ID), ID_VALUE);
        assert_eq!(h.read(reg::CTRL), 0);
        assert_eq!(h.read(reg::execctrl(2)), 31 << 8, "wrap_top resets to 31");
        assert_eq!(h.read(reg::shiftctrl(3)), 0b1100, "both shifts right");
        // Every FIFO empty.
        assert_eq!(h.read(reg::FSTAT), 0x0F00_0F00);
    })
}

#[test]
fn program_memory_roundtrip() -> TestResult {
    with_chip(|mut h| {
        let words: Vec<u32> = (0..32u32).map(|i| (i * 0x1357 + 0x2468) & 0xFFFF).collect();
        h.write_burst(0, &words);
        assert_eq!(h.read_burst(0, 32), words);
        // Configuration registers keep only their defined bits.
        h.write(reg::pinctrl(1), 0xFFFF_FFFF);
        assert_eq!(h.read(reg::pinctrl(1)), 0x0F7F_FFFF);
        h.write(reg::clkdiv(0), 0x1234_5678);
        assert_eq!(h.read(reg::clkdiv(0)), 0x34_5678);
    })
}

#[test]
fn program_memory_per_state_machine() -> TestResult {
    with_chip(|mut h| {
        assert_eq!(h.read(reg::IMEM_PAGE), 0xF0, "page 0 of every memory");
        // Page 0 of SM0 and SM1 differ; page 5 of SM2.
        let a: Vec<u32> = (0..32u32).map(|i| 0x1000 + i).collect();
        let b: Vec<u32> = (0..32u32).map(|i| 0x2000 + i).collect();
        let c: Vec<u32> = (0..32u32).map(|i| 0x3000 + i).collect();
        h.write_burst(0, &a);
        h.write(reg::IMEM_PAGE, 0x20);
        h.write_burst(0, &b);
        h.write(reg::IMEM_PAGE, 0x45);
        h.write_burst(0, &c);
        h.write(reg::IMEM_PAGE, 0x10);
        assert_eq!(h.read_burst(0, 32), a);
        h.write(reg::IMEM_PAGE, 0x20);
        assert_eq!(h.read_burst(0, 32), b);
        h.write(reg::IMEM_PAGE, 0x45);
        assert_eq!(h.read_burst(0, 32), c);
        // Reads come from the lowest selected memory.
        h.write(reg::IMEM_PAGE, 0xC0);
        assert_eq!(h.read_burst(0, 32), a, "SM2 page 0 got the broadcast");
        assert_eq!(h.read(reg::IMEM_PAGE), 0xC0);
    })
}

#[test]
fn long_program_and_far_jumps() -> TestResult {
    // SM0 runs code past word 31: a counted loop in page 1 sets GPIO 8, then
    // `out pc, 8` jumps to word 100 (page 3), which clears it and waits.
    let program = code! {
        set_count = 1;
        x = 3;
        for _ in 1..36 {
            nop();
        }
        while { dec(x) } {} // word 36
        set(pins, 1);
        pull();
        shift_out(pc, 8);
        for _ in 40..100 {
            nop();
        }
        set(pins, 0); // word 100
        loop {}
    };
    assert_eq!(program.len(), 102);
    assert_eq!(program.instructions[100], instr!(set(pins, 0)));
    with_chip(|mut h| {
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
        h.enable(1);
        h.ticks(100);
        assert_eq!(h.uo() & 1, 1, "reached the code in page 1");
        assert_eq!(h.read(reg::pc(0)), 38, "waiting on pull");
        h.write(reg::txf(0), 100);
        h.ticks(10);
        assert_eq!(h.uo() & 1, 0, "cleared by the code at word 100");
        assert_eq!(h.read(reg::pc(0)), 101);
    })
}

#[test]
fn host_access_to_a_running_memory() -> TestResult {
    // An echo loop keeps working while the host reads and rewrites its memory.
    let program = echo();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        h.enable(1);
        let words: Vec<u32> = program.instructions.iter().map(|&i| u32::from(i)).collect();
        for w in 0..12u32 {
            h.write(reg::txf(0), w);
            assert_eq!(h.read_burst(0, 3), words);
            h.write_burst(0, &words);
            assert_eq!(h.read(reg::rxf(0)), w);
        }
    })
}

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
    with_chip(|mut h| {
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
        assert_eq!(h.read(reg::PADOUT) & 0xFFFF, 0b0011_0000_0001_1101);
    })
}

#[test]
fn x_y_loops_and_fifos() -> TestResult {
    // Pulls a count n, then n + 1 words, and pushes back the last one.
    let program = code! {
        loop {
            pull();
            shift_out(y, 32); // y = n
            for _ in 0..=y {
                pull();
                x = osr;
            }
            isr = x;
            push();
        }
    };
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        h.enable(1);
        h.write(reg::txf(0), 2); // y = 2 => three words, keeps the last
        for w in [5u32, 7, 0xDEAD_BEEF] {
            h.write(reg::txf(0), w);
        }
        h.ticks(50);
        assert_eq!(h.read(reg::FSTAT) & (1 << 8), 0, "RX FIFO 0 has a word");
        assert_eq!(h.read(reg::rxf(0)), 0xDEAD_BEEF);
        assert_eq!(h.read(reg::FSTAT) & (1 << 8), 1 << 8, "pop emptied it");
    })
}

#[test]
fn fifo_order_and_capacity() -> TestResult {
    let program = echo();
    for sm in 0..4u8 {
        let depth = FIFO_DEPTHS[sm as usize];
        let full_bit = 1 << (16 + sm);
        with_chip(|mut h| {
            h.load(&program);
            h.configure(sm, &program, SmSetup::default());
            for w in 0..depth - 1 {
                h.write(reg::txf(sm), 100 + w);
            }
            assert_eq!(
                h.read(reg::FSTAT) & full_bit,
                0,
                "TX FIFO {sm} not full yet"
            );
            for w in depth - 1..depth + 2 {
                h.write(reg::txf(sm), 100 + w);
            }
            assert_ne!(h.read(reg::FSTAT) & full_bit, 0, "TX FIFO {sm} full");
            assert_eq!(
                h.read(reg::FDEBUG),
                1 << (16 + sm),
                "host wrote to the full TX FIFO {sm}"
            );
            h.enable(1 << sm);
            h.ticks(80);
            assert_eq!(h.read(reg::FSTAT) & 0xF, 1 << sm, "RX FIFO {sm} full");
            // TX empties into RX (as deep) while the state machine drains it;
            // the words pushed while TX was full were dropped.
            let got: Vec<u32> = (0..depth).map(|_| h.read(reg::rxf(sm))).collect();
            assert_eq!(got, (100..100 + depth).collect::<Vec<u32>>(), "SM{sm}");
            assert_eq!(h.read(reg::rxf(sm)), 0, "empty RX FIFO {sm} reads 0");
        })?;
    }
    Ok(())
}

#[test]
fn fifo_stream_and_burst_reads() -> TestResult {
    let program = echo();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(2, &program, SmSetup::default());
        h.enable(0b100);
        let mut next = 0u32;
        // With the SM echoing, TX and RX together take 1.5 times a FIFO's
        // depth.
        let chunk = FIFO_DEPTHS[2] * 3 / 2;
        for round in 0..8u32 {
            let words: Vec<u32> = (0..chunk).map(|i| round << 16 | i).collect();
            for &w in &words {
                h.write(reg::txf(2), w);
            }
            h.ticks(200);
            if round % 2 == 0 {
                for &w in &words {
                    assert_eq!(h.read(reg::rxf(2)), w, "word {next}");
                    next += 1;
                }
            } else {
                // Burst read: the FIFO address does not auto-increment.
                assert_eq!(
                    h.read_burst(reg::rxf(2), chunk as usize),
                    words,
                    "burst from word {next}"
                );
                next += chunk;
            }
        }
        assert_eq!(h.read(reg::FSTAT) & (1 << 10), 1 << 10, "RX FIFO 2 empty");
    })
}

#[test]
fn fifo_debug_flags() -> TestResult {
    let program = echo();
    let depth = FIFO_DEPTHS[1];
    with_chip(|mut h| {
        assert_eq!(h.read(reg::FDEBUG), 0);
        h.load(&program);
        h.configure(1, &program, SmSetup::default());
        // A read of an empty RX FIFO: the 0 is not data.
        assert_eq!(h.read(reg::rxf(1)), 0);
        assert_eq!(h.read(reg::FDEBUG), 1 << 1, "RX underflow on SM1");
        // A write to a full TX FIFO is dropped.
        for w in 0..=depth {
            h.write(reg::txf(1), 100 + w);
        }
        assert_eq!(h.read(reg::FDEBUG), 1 << 1 | 1 << 17, "TX overflow on SM1");
        h.write(reg::FDEBUG, 1 << 1 | 1 << 17);
        assert_eq!(h.read(reg::FDEBUG), 0, "write 1 to clear");
        // Echoing empties TX into RX, then `pull` waits on the empty TX FIFO.
        h.enable(0b10);
        h.ticks(100);
        assert_eq!(h.read(reg::FDEBUG), 1 << 25, "TX stall on SM1");
        h.write(reg::FDEBUG, 1 << 25);
        // One more word: RX is full, so `push` waits.
        h.write(reg::txf(1), 200);
        h.ticks(50);
        assert_eq!(h.read(reg::FDEBUG) & 1 << 9, 1 << 9, "RX stall on SM1");
        let got: Vec<u32> = (0..=depth).map(|_| h.read(reg::rxf(1))).collect();
        let mut expected: Vec<u32> = (100..100 + depth).collect();
        expected.push(200);
        assert_eq!(got, expected, "nothing lost");
    })
}

#[test]
fn empty_read_keeps_a_word_pushed_meanwhile() -> TestResult {
    // Pushes all ones `x + 1` steps after pulling `x`: in the middle of the
    // host read that follows the enable, once the port has taken the word
    // to send (a few cycles after the command byte).
    let program = code! {
        pull();
        x = osr;
        for _ in 0..=x {}
        isr = !null;
        push();
        loop {}
    };
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        h.write(reg::txf(0), 30);
        h.enable(0b1);
        assert_eq!(h.read(reg::rxf(0)), 0, "empty when the read started");
        assert_eq!(h.read(reg::FDEBUG) & 1, 1, "RX underflow on SM0");
        assert_eq!(
            h.read(reg::rxf(0)),
            u32::MAX,
            "the word pushed during the read is still there"
        );
    })
}

/// Every SCK speed from clk down to clk / 7, on both halves of the clock
/// period, single and quad.
fn spi_timings() -> impl Iterator<Item = (SpiTiming, bool)> {
    (1..=7).flat_map(|half| {
        (0..2).flat_map(move |offset| {
            [false, true].map(move |quad| (SpiTiming { half, offset }, quad))
        })
    })
}

#[test]
fn host_port_at_every_sck_speed() -> TestResult {
    let program = echo();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(1, &program, SmSetup::default());
        h.enable(0b10);
        let mut seed = 0x1234_5678u32;
        let mut random = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed
        };
        for (spi, quad) in spi_timings() {
            h.set_quad(quad);
            h.spi = spi;
            let what = format!("{spi:?}, quad {quad}");
            assert_eq!(h.read(reg::ID), ID_VALUE, "{what}");
            // Registers in a burst, there and back.
            // (Not the FIFO link bit: it would take an RX FIFO from the host.)
            let config: Vec<u32> = (0..3).map(|_| random() & !(1 << 4)).collect();
            h.write_burst(reg::clkdiv(2), &config);
            let masks = [0x00FF_FFFF, 0x003F_FFFF, 0x001F_1F7F];
            let expected: Vec<u32> = config.iter().zip(masks).map(|(c, m)| c & m).collect();
            assert_eq!(h.read_burst(reg::clkdiv(2), 3), expected, "{what}");
            // Program memory of state machine 3, a page in one burst.
            let code: Vec<u32> = (0..32).map(|_| random() & 0xFFFF).collect();
            h.write(reg::IMEM_PAGE, 0x83);
            h.write_burst(0, &code);
            assert_eq!(h.read_burst(0, 32), code, "{what}");
            h.write(reg::IMEM_PAGE, 0xF0);
            // FIFOs: a burst in, one word at a time and a burst out.
            let words: Vec<u32> = (0..8).map(|_| random()).collect();
            h.write_burst(reg::txf(1), &words);
            h.ticks(40);
            assert_eq!(h.read(reg::rxf(1)), words[0], "{what}");
            assert_eq!(h.read_burst(reg::rxf(1), 7), &words[1..], "{what}");
            assert_eq!(
                h.read(reg::FSTAT) & (1 << 9),
                1 << 9,
                "{what}: RX FIFO 1 empty"
            );
            h.spi = SpiTiming::default();
            h.set_quad(false);
        }
        assert_eq!(
            h.read(reg::FDEBUG) & 0x000F_000F,
            0,
            "no word lost or read twice"
        );
    })
}

#[test]
fn a_fifo_word_is_read_when_its_first_bit_is() -> TestResult {
    let program = echo();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        h.enable(0b1);
        // RX underflow and TX overflow flags.
        let lost = |h: &mut Harness<'_>| h.read(reg::FDEBUG) & 0x000F_000F;
        for (spi, quad) in spi_timings() {
            h.set_quad(quad);
            h.spi = spi;
            let what = format!("{spi:?}, quad {quad}");
            let edge = if quad { 4 } else { 1 };
            h.write_burst(reg::txf(0), &[0xA000_0001, 0x5000_0002, 0xC000_0003]);
            h.ticks(40);
            // Command and dummy edges only: the port has the first word
            // ready, and the FIFO keeps it.
            h.spi_begin(false, reg::rxf(0));
            h.spi_end();
            // First bit (nibble) only: the word is read.
            h.spi_begin(false, reg::rxf(0));
            assert_eq!(h.spi_edges(0, 1), 0xA000_0001 >> (32 - edge), "{what}");
            h.spi_end();
            // A whole word: the next one was made ready, and stays.
            assert_eq!(h.read(reg::rxf(0)), 0x5000_0002, "{what}");
            assert_eq!(h.read(reg::FSTAT) & (1 << 8), 0, "{what}: a word left");
            assert_eq!(h.read(reg::rxf(0)), 0xC000_0003, "{what}");
            assert_eq!(
                h.read(reg::FSTAT) & (1 << 8),
                1 << 8,
                "{what}: RX FIFO 0 empty"
            );
            assert_eq!(lost(&mut h), 0, "{what}");
            // Empty: an aborted read does not count as an underflow, a
            // read does.
            h.spi_begin(false, reg::rxf(0));
            h.spi_end();
            assert_eq!(lost(&mut h), 0, "{what}");
            assert_eq!(h.read(reg::rxf(0)), 0, "{what}");
            assert_eq!(lost(&mut h), 1, "{what}: RX underflow on SM0");
            h.write(reg::FDEBUG, 1);
            h.spi = SpiTiming::default();
            h.set_quad(false);
        }
    })
}

#[test]
fn fifo_flush_on_restart() -> TestResult {
    let program = echo();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        for w in 0..20u32 {
            h.write(reg::txf(0), w);
        }
        h.enable(0b1);
        h.ticks(20);
        h.enable(0);
        for w in 0..20u32 {
            h.write(reg::txf(0), 50 + w);
        }
        h.restart(0b1, 0);
        h.ticks(10);
        let fstat = h.read(reg::FSTAT);
        assert_eq!(
            fstat & (1 << 24 | 1 << 8),
            1 << 24 | 1 << 8,
            "both FIFOs of SM0 empty"
        );
        assert_eq!(h.read(reg::rxf(0)), 0);
        // Still works after the flush.
        h.write(reg::txf(0), 7);
        h.enable(0b1);
        h.ticks(50);
        assert_eq!(h.read(reg::rxf(0)), 7);
    })
}

/// Decodes 8N1 frames from a sampled line, `bit` system cycles per bit.
fn decode_uart(samples: &[bool], bit: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut i = 1;
    while i < samples.len() {
        if samples[i - 1] && !samples[i] {
            // Falling edge = start bit; sample in the middle of each bit.
            let mid = i + bit / 2;
            if mid + 9 * bit >= samples.len() {
                break;
            }
            assert!(!samples[mid], "start bit");
            let mut byte = 0u8;
            for b in 0..8 {
                byte |= u8::from(samples[mid + (b + 1) * bit]) << b;
            }
            assert!(samples[mid + 9 * bit], "stop bit");
            bytes.push(byte);
            i = mid + 9 * bit;
        } else {
            i += 1;
        }
    }
    bytes
}

#[test]
fn uart_tx() -> TestResult {
    // 8 steps per bit.
    let program = programs::uart::tx(8);
    let samples = Rc::new(RefCell::new(Vec::new()));
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    let mut h = Harness::new(chip);

    // TX on GPIO 8 (uo[0]); 2 cycles per step => 16 cycles per bit.
    h.load(&program);
    h.configure(
        2,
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
    h.exec(2, instr!(set(pins, 1))); // idle high
    assert_eq!(h.uo() & 1, 1);
    for byte in [0x55u32, 0xA3, 0x00, 0xFF] {
        h.write(reg::txf(2), byte);
    }
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 1 == 1)
    }));
    h.enable(0b100);
    h.ticks(16 * 10 * 4 + 200);
    assert_eq!(
        decode_uart(&samples.borrow(), 16),
        vec![0x55, 0xA3, 0x00, 0xFF]
    );
    Ok(())
}

#[test]
fn uart_tx_at_115200_baud() -> TestResult {
    // 8 steps per bit at exactly 115,200 baud with the fractional divider
    // (65.105 clocks a step), read by a receiver with an exact baud clock
    // that samples each bit at its centre.
    let program = programs::uart::tx(8);
    let samples = Rc::new(RefCell::new(Vec::new()));
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins {
            out_base: 8,
            set_base: 8,
            ..Pins::default()
        };
        h.configure_at(2, &program, programs::uart::step_hz(115_200, 8), pins);
        assert_eq!(h.read(reg::clkdiv(2)), 0x001B_0040);
        h.exec(2, instr!(set(pins, 1)));
        let bytes = [0x55u32, 0xA3, 0x00, 0xFF, 0x0F, 0x80];
        for byte in bytes {
            h.write(reg::txf(2), byte);
        }
        let sink = samples.clone();
        h.monitor = Some(Box::new(move |chip, _| {
            sink.borrow_mut().push(chip.uo_out & 1 == 1)
        }));
        h.enable(0b100);
        h.ticks(6 * 5209 + 500);
    })?;
    let samples = samples.borrow();
    let bit = 60_000_000.0 / 115_200.0; // 520.83 clocks
    let start = samples.iter().position(|&s| !s).expect("a start bit");
    let mut got = Vec::new();
    for k in 0..6 {
        // Back to back frames: frame k starts 10 bits after the first, to
        // within 2 clocks (steps land on whole clocks, and the rate is 20 ppm
        // slow: half a clock after 5 frames).
        let frame = start as f64 + 10.0 * bit * k as f64;
        let edge = (frame.floor() as usize - 2..frame.ceil() as usize + 2)
            .find(|&i| samples[i - 1] && !samples[i])
            .unwrap_or_else(|| panic!("frame {k}: no start edge near {frame:.1}"));
        assert!((edge as f64 - frame).abs() <= 2.0, "frame {k} at {edge}, expected {frame:.1}");
        let at = |n: f64| samples[(edge as f64 + (n + 0.5) * bit) as usize];
        assert!(!at(0.0), "start bit");
        assert!(at(9.0), "stop bit");
        got.push((1..=8).fold(0u32, |v, n| v | u32::from(at(n as f64)) << (n - 1)));
    }
    assert_eq!(got, [0x55, 0xA3, 0x00, 0xFF, 0x0F, 0x80]);
    Ok(())
}

#[test]
fn uart_rx() -> TestResult {
    // 8 steps per bit, framing errors on IRQ 4.
    let program = programs::uart::rx(8, 4);
    with_chip(|mut h| {
        // RX on GPIO 8 = ui_in[3]; 3 cycles per step => 24 cycles per bit.
        h.load(&program);
        h.configure(
            3,
            &program,
            SmSetup {
                clkdiv: 2,
                pins: Pins {
                    in_base: 8,
                    jmp_pin: 8,
                    ..Pins::default()
                },
            },
        );

        // Line idle high, then the frames.
        let bit = 24u64;
        let mut line = vec![true; 40];
        for byte in [0x41u8, 0xC3, 0x5A] {
            line.push(false);
            for b in 0..8 {
                line.push((byte >> b) & 1 == 1);
            }
            line.extend([true, true]);
        }
        // A framing error: stop bit low, then the line returns high.
        line.push(false);
        line.extend([true; 8]);
        line.extend([false, false]);
        line.extend([true; 6]);
        let start = h.cycle + 50;
        h.external = Some(Box::new(move |chip, cycle| {
            let idx = cycle.saturating_sub(start) / bit;
            let level = line.get(idx as usize).copied().unwrap_or(true);
            chip.ui_in = (chip.ui_in & !0b1000) | (u8::from(level) << 3);
        }));
        h.ticks(10);
        h.enable(0b1000);
        h.ticks((bit * 80) as usize);
        let got: Vec<u32> = (0..3).map(|_| h.read(reg::rxf(3)) >> 24).collect();
        assert_eq!(got, vec![0x41, 0xC3, 0x5A]);
        assert_eq!(h.read(reg::IRQ) & (1 << 4), 1 << 4, "framing error flagged");
        h.write(reg::IRQ, 1 << 4);
        assert_eq!(h.read(reg::IRQ), 0);
    })
}

#[test]
fn spi_master_loopback() -> TestResult {
    // SCK low for 3 steps and high for 2. MISO goes through the two-flop input
    // synchroniser, so the low phase is one step longer than a bare half period.
    let program = programs::spi::master(3, 2, 8);
    with_chip(|mut h| {
        // MOSI on GPIO 9 (uo[1]), SCK on GPIO 10 (uo[2]), MISO on GPIO 9 (ui[4]).
        let pins = Pins {
            out_base: 9,
            side_base: 10,
            in_base: 9,
            ..Pins::default()
        };
        h.load(&program);
        h.configure(
            0,
            &program,
            SmSetup {
                pins,
                ..SmSetup::default()
            },
        );

        // Wire MOSI back to MISO, and count SCK rising edges.
        let edges = Rc::new(RefCell::new(0u32));
        let counter = edges.clone();
        let mut last_sck = false;
        h.external = Some(Box::new(move |chip, _| {
            let mosi = (chip.uo_out >> 1) & 1;
            chip.ui_in = (chip.ui_in & !0b1_0000) | (mosi << 4);
            let sck = (chip.uo_out >> 2) & 1 == 1;
            if sck && !last_sck {
                *counter.borrow_mut() += 1;
            }
            last_sck = sck;
        }));

        let bytes = [0xA5u32, 0x3C, 0xFF, 0x01];
        for b in bytes {
            h.write(reg::txf(0), b << 24); // MSB first from the top of OSR
        }
        h.enable(1);
        h.ticks(300);
        assert_eq!(*edges.borrow(), 32, "8 clocks per byte, then SCK idles low");
        assert_eq!(
            (h.uo() >> 2) & 1,
            0,
            "SCK idles low while stalled on autopull"
        );
        let got: Vec<u32> = (0..4).map(|_| h.read(reg::rxf(0))).collect();
        assert_eq!(got, bytes.to_vec());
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
    with_chip(|mut h| {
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
        assert_eq!(h.read(reg::FSTAT) & 1 << 10, 1 << 10, "no event yet");
        h.write(reg::IRQ_FORCE, 1 << 3);
        h.ticks(20);
        assert_eq!(h.read(reg::IRQ), 0, "the taken jump cleared the flag");
        assert_eq!(h.read(reg::rxf(2)), u32::MAX, "one event");
        assert_eq!(h.read(reg::FSTAT) & 1 << 10, 1 << 10, "only one");
        h.write(reg::IRQ_FORCE, 1 << 2);
        h.ticks(20);
        assert_eq!(h.read(reg::IRQ), 1 << 2, "another flag is left alone");
        assert_eq!(h.read(reg::FSTAT) & 1 << 10, 1 << 10, "and does not jump");
    })
}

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
    with_chip(|mut h| {
        h.load(program);
        let pins = Pins {
            set_base: 8,
            ..Pins::default()
        };
        h.configure(0, program, SmSetup { clkdiv, pins });
        h.external = Some(Box::new(move |chip, _| {
            if chip.uo_out & 1 == 1 {
                *counter.borrow_mut() += 1;
            }
        }));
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
            assert_eq!(h.read(reg::rxf(0)), 0, "X is 0 after a timeout");
            assert_eq!(h.read(reg::FSTAT) & 1 << 8, 1 << 8, "a single push");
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
        assert_eq!(h.read(reg::FSTAT) & 1 << 8, 1 << 8, "nothing pushed yet");
        h.write(reg::IRQ_FORCE, 1 << 2);
        h.ticks(400);
        assert_eq!(h.uo() & 1, 0, "the event ended the wait");
        assert_eq!(h.read(reg::IRQ), 0, "and was consumed");
        let left = h.read(reg::rxf(0));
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
        assert_eq!(h.read(reg::rxf(0)), 0);
    })?;
    let program = timed_wait(0);
    with_chip(|mut h| {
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
        h.write(reg::IRQ_FORCE, 1 << 2);
        h.enable(1);
        h.ticks(50);
        assert_eq!(h.read(reg::rxf(0)), 0, "a timeout");
        assert_eq!(h.read(reg::IRQ), 1 << 2, "the event is still there");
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
        assert_eq!(h.read(reg::pc(0)), 2);
        h.write(reg::IRQ_FORCE, 1 << 2);
        h.ticks(50);
        assert_eq!(h.read(reg::rxf(0)), 20, "X untouched");
    })?;
    Ok(())
}

/// Adds one to every word: pull, increment, push. Its TX FIFO is fed by
/// the RX FIFO of state machine `source`.
#[program(shift(tx_link = source))]
fn linked_increment(source: u8) {
    pull();
    x = !osr;
    if dec(x) {} // x = !osr - 1
    isr = !x; // osr + 1
    push();
}

#[test]
fn fifo_link_between_two_machines() -> TestResult {
    // Host -> SM0 -> SM1 -> host: SM0 echoes into its RX FIFO, which feeds
    // the TX FIFO of SM1, and SM1 adds one.
    let first = echo();
    let second = linked_increment(0).relocated(first.len() as u8);
    assert_eq!(second.config.shift.tx_link, Some(0));
    assert_eq!(
        second.registers(0, Pins::default()).shiftctrl >> 4 & 7,
        0b001,
        "SHIFTCTRL[6:4]"
    );
    with_chip(|mut h| {
        h.load(&first);
        h.load(&second);
        h.configure(0, &first, SmSetup::default());
        // SM1 runs 16 times slower: the words queue up in both FIFOs.
        h.configure(
            1,
            &second,
            SmSetup {
                clkdiv: 15,
                ..SmSetup::default()
            },
        );
        h.exec(1, u16::from(second.origin)); // jmp to its code
        assert_eq!(h.read(reg::shiftctrl(1)) >> 4 & 7, 0b001);
        h.enable(0b11);

        let words: Vec<u32> = (0..40u32)
            .map(|i| i.wrapping_mul(0x9E37_79B9) | 1)
            .collect();
        let mut got = Vec::new();
        for chunk in words.chunks(4) {
            h.write_burst(reg::txf(0), chunk);
            h.ticks(400);
            assert_eq!(
                h.read(reg::FSTAT) & 1 << 8,
                1 << 8,
                "RX FIFO of SM0 drained by the link"
            );
            got.extend(h.read_burst(reg::rxf(1), chunk.len()));
        }
        let expected: Vec<u32> = words.iter().map(|w| w.wrapping_add(1)).collect();
        assert_eq!(got, expected, "every word once, in order");
        assert_eq!(
            h.read(reg::FSTAT) & 0x0F00_0F00,
            0x0F00_0F00,
            "all FIFOs empty at the end"
        );

        // Back-pressure: with SM1 stopped, 8 words fill its TX FIFO, 8 more
        // stay in the RX FIFO of SM0, and SM0 stalls on the next push.
        h.enable(0b01);
        for burst in 0..3 {
            h.write_burst(reg::txf(0), &[burst; 8]);
            h.ticks(200);
        }
        let fstat = h.read(reg::FSTAT);
        assert_eq!(fstat & 1 << 17, 1 << 17, "TX FIFO of SM1 full");
        assert_eq!(fstat & 1, 1, "RX FIFO of SM0 full");
        assert_eq!(
            h.read(reg::rxf(0)),
            1,
            "a host read of the linked FIFO shows its oldest word"
        );
        assert_eq!(h.read(reg::rxf(0)), 1, "and does not remove it");
        // A host write to the linked TX FIFO is ignored.
        h.enable(0b11);
        h.write(reg::txf(1), 0xDEAD_BEEF);
        let mut rest = Vec::new();
        for _ in 0..3 {
            h.ticks(3000);
            rest.extend(h.read_burst(reg::rxf(1), 8));
        }
        let expected: Vec<u32> = [0u32, 1, 2]
            .iter()
            .flat_map(|&burst| [burst + 1; 8])
            .collect();
        assert_eq!(rest, expected, "nothing lost or added under back-pressure");
        assert_eq!(h.read(reg::FSTAT) & 0x0F00_0F00, 0x0F00_0F00);
    })
}

#[test]
fn fifo_link_both_ways() -> TestResult {
    // SM2 and SM3 linked in both directions pass one word round and round:
    // each adds one, so the word counts the hops.
    let from_3 = linked_increment(3);
    let from_2 = linked_increment(2);
    with_chip(|mut h| {
        h.load(&from_3);
        h.configure(2, &from_3, SmSetup::default());
        h.configure(3, &from_2, SmSetup::default());
        // Seed: with the link off, the host puts one word in the TX FIFO of SM2.
        let linked = from_3.registers(0, Pins::default()).shiftctrl;
        h.write(reg::shiftctrl(2), linked & !(1 << 4));
        h.write(reg::txf(2), 100);
        h.write(reg::shiftctrl(2), linked);
        h.enable(0b1100);
        h.ticks(500);
        // Without the links the word stops in the next RX FIFO it reaches.
        h.write(reg::shiftctrl(2), 0b1100);
        h.write(reg::shiftctrl(3), 0b1100);
        h.ticks(50);
        let empty = h.read(reg::FSTAT) >> 10 & 3;
        assert!(
            empty == 0b01 || empty == 0b10,
            "the word is in one RX FIFO: {empty:02b}"
        );
        let hops = h.read(reg::rxf(2)).max(h.read(reg::rxf(3)));
        assert!(hops > 130, "the word went round: {hops}");
        assert_eq!(
            h.read(reg::FSTAT) & 0x0F00_0F00,
            0x0F00_0F00,
            "one word only"
        );
    })
}

#[test]
fn fifo_link_chain_of_four() -> TestResult {
    // Host -> SM0 -> SM1 -> SM2 -> SM3 -> host: each state machine takes
    // its words from the one before it and adds one.
    let first = echo();
    let next: Vec<_> = (0..3u8)
        .map(|source| linked_increment(source).relocated(first.len() as u8))
        .collect();
    with_chip(|mut h| {
        h.load(&first);
        h.load(&next[0]);
        h.configure(0, &first, SmSetup::default());
        for (sm, program) in (1..).zip(&next) {
            h.configure(sm, program, SmSetup::default());
            h.exec(sm, u16::from(program.origin));
        }
        h.enable(0b1111);
        let words: Vec<u32> = (0..24u32)
            .map(|i| i.wrapping_mul(0x0101_0101) ^ 0x8000_0000)
            .collect();
        let mut got = Vec::new();
        for chunk in words.chunks(8) {
            h.write_burst(reg::txf(0), chunk);
            h.ticks(300);
            got.extend(h.read_burst(reg::rxf(3), chunk.len()));
        }
        let expected: Vec<u32> = words.iter().map(|w| w.wrapping_add(3)).collect();
        assert_eq!(got, expected, "three hops, in order");
        assert_eq!(
            h.read(reg::FSTAT) & 0x0F00_0F00,
            0x0F00_0F00,
            "all FIFOs empty at the end"
        );
    })
}

#[test]
fn fifo_link_one_source_two_takers() -> TestResult {
    // The RX FIFO of SM0 feeds the TX FIFOs of SM2 and SM3: both get every
    // word, and a word moves only when both have room.
    let first = echo();
    let taker = linked_increment(0).relocated(first.len() as u8);
    with_chip(|mut h| {
        h.load(&first);
        h.load(&taker);
        h.configure(0, &first, SmSetup::default());
        for sm in [2, 3] {
            h.configure(sm, &taker, SmSetup::default());
            h.exec(sm, u16::from(taker.origin));
        }
        // SM3 stopped: its TX FIFO fills, then nothing moves.
        let depth = FIFO_DEPTHS[3];
        let words: Vec<u32> = (1..=3 * depth).collect();
        h.enable(0b0101);
        for burst in words.chunks(8) {
            h.write_burst(reg::txf(0), burst);
            h.ticks(300);
        }
        // SM2 saw as many words as SM3 has room for: a full TX FIFO of
        // SM3, the same words through SM2 into its RX FIFO, as deep.
        let fstat = h.read(reg::FSTAT);
        assert_eq!(fstat & 1 << 19, 1 << 19, "TX FIFO of SM3 full");
        assert_eq!(fstat & 1 << 2, 1 << 2, "RX FIFO of SM2 full");
        let mut got = [h.read_burst(reg::rxf(2), depth as usize), Vec::new()];
        h.ticks(300);
        assert_eq!(
            h.read(reg::FSTAT) & 1 << 10,
            1 << 10,
            "SM2 got nothing more while SM3 is full"
        );
        // With SM3 running both get all the words.
        h.enable(0b1101);
        for _ in 0..3 {
            h.ticks(300);
            got[0].extend(h.read_burst(reg::rxf(2), depth as usize));
            got[1].extend(h.read_burst(reg::rxf(3), depth as usize));
        }
        got[0].truncate(words.len()); // the last burst found the FIFO empty
        let expected: Vec<u32> = words.iter().map(|w| w + 1).collect();
        assert_eq!(got[0], expected, "SM2 got every word once");
        assert_eq!(got[1], expected, "SM3 got every word once");
    })
}

#[test]
fn fifo_link_to_its_own_fifo() -> TestResult {
    // The TX FIFO of SM1 is fed by its own RX FIFO: what it pushes comes
    // back to it, through 16 words of queue.
    let program = code! {
        shift(tx_link = 1);
        out_count = 4;
        // Pushes 16 words (15 down to 0) without pulling any: more than
        // one FIFO holds.
        x = 15;
        for _ in 0..=x {
            isr = x;
            push();
        }
        // Then pulls them back, in order, and shows them on GPIO 8 to 11.
        loop {
            pull();
            shift_out(pins, 4);
        }
    };
    with_chip(|mut h| {
        h.load(&program);
        h.configure(
            1,
            &program,
            SmSetup {
                clkdiv: 3,
                pins: Pins {
                    out_base: 8,
                    ..Pins::default()
                },
            },
        );
        h.enable(0b0010);
        let mut seen = vec![0];
        for _ in 0..800 {
            h.ticks(1);
            let value = u32::from(h.uo() & 15);
            if seen.last() != Some(&value) {
                seen.push(value);
            }
        }
        let expected: Vec<u32> = std::iter::once(0).chain((0..16).rev()).collect();
        assert_eq!(seen, expected, "16 words queued and returned in order");
        assert_eq!(
            h.read(reg::FSTAT) & 0x0200_0200,
            0x0200_0200,
            "both FIFOs of SM1 empty again"
        );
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
    with_chip(|mut h| {
        // The raiser goes right after the waiter in instruction memory.
        let offset = waiter.len() as u8;
        let raiser = raiser.relocated(offset);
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
        assert_eq!(h.read(reg::IRQ) & 2, 0, "wait 1 irq clears the flag");
        assert_eq!(h.read(reg::pc(0)), 2);
        assert_eq!(h.read(reg::pc(1)), u32::from(offset) + 3);
    })
}

#[test]
fn waveform() -> TestResult {
    // Keeps a VCD of the UART transmitter for Surfer (`make waveform`).
    std::fs::create_dir_all("build").ok();
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let config =
        ferisc_test::harness::model_config().with_inner(|c| c.enable_tracing(Some(Waveform::Vcd)));
    let mut chip = runtime.create_model::<Chip>(&config)?;
    let mut trace: TraceFile<'_> = chip.open_trace("build/ferisc.vcd");
    let mut time = 0u64;
    chip.ena = 1;
    chip.ui_in = 0b010;
    chip.rst_n = 0;
    for cycle in 0..64 {
        if cycle == 4 {
            chip.rst_n = 1;
        }
        for clk in [0, 1] {
            chip.clk = clk;
            chip.eval();
            time += 8_333; // 60 MHz
            trace.dump(time);
        }
    }
    Ok(())
}

#[test]
fn host_quad_mode() -> TestResult {
    let program = echo();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(3, &program, SmSetup::default());
        h.set_quad(true);
        let start = h.cycle;
        assert_eq!(h.read(reg::ID), ID_VALUE);
        // The command byte goes on 4 lanes too: 2 + 6 dummy + 8 SCK
        // cycles at the speed of the system clock, plus the CS edges.
        let cycles = (h.cycle - start) as usize - SPI_CS_HIGH;
        assert_eq!(cycles, 2 + 6 + 8 + 1, "a one-word quad read");
        assert_eq!(h.read(reg::HOST_CFG), 1);
        h.write(reg::clkdiv(0), 0x1234);
        assert_eq!(h.read(reg::clkdiv(0)), 0x1234);
        let words: Vec<u32> = (0..40u32).map(|i| i.wrapping_mul(0x9E37_79B9)).collect();
        h.enable(0b1000);
        // Streams in bursts of 8 words (the FIFOs are 8 deep).
        for chunk in words.chunks(8) {
            h.write_burst(reg::txf(3), chunk);
            h.ticks(20);
            assert_eq!(h.read_burst(reg::rxf(3), chunk.len()), chunk);
        }
        // GPIO12..14 come back once quad mode is off.
        h.set_quad(false);
        assert_eq!(h.read(reg::HOST_CFG), 0);
        assert_eq!(h.read(reg::ID), ID_VALUE);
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
    with_chip(|mut h| {
        let program = square_wave();
        h.load(&program);
        let pins = Pins {
            set_base: 8,
            ..Pins::default()
        };
        h.configure(0, &program, SmSetup { clkdiv, pins });
        h.set_clkdiv(0, clkdiv, frac);
        let mut last = 0;
        h.monitor = Some(Box::new(move |chip, cycle| {
            let level = chip.uo_out & 1;
            if level == 1 && last == 0 {
                log.borrow_mut().push(cycle);
            }
            last = level;
        }));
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
    let value = ferisc::config::clock_divider(60_000_000, 6_144_000).unwrap();
    assert_eq!(value, 8 | 196 << 16);
    assert_eq!(ferisc::config::clock_divider(60_000_000, 60_000_000), Some(0));
    assert_eq!(ferisc::config::clock_divider(60_000_000, 600), None, "over 65,536 cycles");
    assert_eq!(ferisc::config::clock_divider(60_000_000, 120_000_000), None, "under a cycle");
    Ok(())
}

#[test]
fn push_if_full_at_the_threshold() -> TestResult {
    // Four bits per `in`, threshold 8: the second `in` reaches it exactly,
    // so each word holds two nibbles, never three.
    let program = code! {
        shift(push_threshold = 8);
        x = 15;
        loop {
            shift_in(x, 4);
            push().if_full();
        }
    };
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        h.enable(1);
        h.ticks(40);
        h.enable(0);
        let words: Vec<u32> = (0..3).map(|_| h.read(reg::rxf(0))).collect();
        assert!(
            words.iter().all(|w| w.count_ones() == 8),
            "8 bits per word: {words:x?}"
        );
    })
}

#[test]
fn restart_clears_the_registers() -> TestResult {
    // A CRC that keeps all 32 bits, so a load of ones stays ones.
    let program = code! {
        coder(crc32);
        loop {}
    };
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        let read_back = |h: &mut Harness<'_>| {
            let mut words = Vec::new();
            for statement in [instr!(isr = x), instr!(isr = y), instr!(isr = crc)] {
                h.exec(0, statement);
                h.exec(0, instr!(push()));
                words.push(h.read(reg::rxf(0)));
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
