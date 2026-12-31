//! UART and SPI, and the waveform to look at.

use crate::bench::*;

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
    let mut h = Harness::from_runtime(&runtime)?;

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
        h.write(Reg::txf(2), byte);
    }
    let sink = samples.clone();
    h.set_monitor(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 1 == 1)
    });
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
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins {
            out_base: 8,
            set_base: 8,
            ..Pins::default()
        };
        h.configure_at(2, &program, programs::uart::step_hz(115_200, 8), pins);
        assert_eq!(h.read(Reg::clkdiv(2)), 0x001B_0040);
        h.exec(2, instr!(set(pins, 1)));
        let bytes = [0x55u32, 0xA3, 0x00, 0xFF, 0x0F, 0x80];
        for byte in bytes {
            h.write(Reg::txf(2), byte);
        }
        let sink = samples.clone();
        h.set_monitor(move |chip, _| {
            sink.borrow_mut().push(chip.uo_out & 1 == 1)
        });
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
    Harness::with_chip(|mut h| {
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
        let start = h.cycle() + 50;
        h.set_external(move |chip, cycle| {
            let idx = cycle.saturating_sub(start) / bit;
            let level = line.get(idx as usize).copied().unwrap_or(true);
            chip.ui_in = (chip.ui_in & !0b1000) | (u8::from(level) << 3);
        });
        h.ticks(10);
        h.enable(0b1000);
        h.ticks((bit * 80) as usize);
        let got: Vec<u32> = (0..3).map(|_| h.read(Reg::rxf(3)) >> 24).collect();
        assert_eq!(got, vec![0x41, 0xC3, 0x5A]);
        assert_eq!(h.read(Reg::IRQ) & (1 << 4), 1 << 4, "framing error flagged");
        h.write(Reg::IRQ, 1 << 4);
        assert_eq!(h.read(Reg::IRQ), 0);
    })
}

#[test]
fn spi_master_loopback() -> TestResult {
    // SCK low for 3 steps and high for 2. MISO goes through the two-flop input
    // synchroniser, so the low phase is one step longer than a bare half period.
    let program = programs::spi::master(3, 2, 8);
    Harness::with_chip(|mut h| {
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
        h.set_external(move |chip, _| {
            let mosi = (chip.uo_out >> 1) & 1;
            chip.ui_in = (chip.ui_in & !0b1_0000) | (mosi << 4);
            let sck = (chip.uo_out >> 2) & 1 == 1;
            if sck && !last_sck {
                *counter.borrow_mut() += 1;
            }
            last_sck = sck;
        });

        let bytes = [0xA5u32, 0x3C, 0xFF, 0x01];
        for b in bytes {
            h.write(Reg::txf(0), b << 24); // MSB first from the top of OSR
        }
        h.enable(1);
        h.ticks(300);
        assert_eq!(*edges.borrow(), 32, "8 clocks per byte, then SCK idles low");
        assert_eq!(
            (h.uo() >> 2) & 1,
            0,
            "SCK idles low while stalled on autopull"
        );
        let got: Vec<u32> = (0..4).map(|_| h.read(Reg::rxf(0))).collect();
        assert_eq!(got, bytes.to_vec());
    })
}

#[test]
fn waveform() -> TestResult {
    // Keeps a VCD of the UART transmitter for Surfer (`make waveform`).
    let build = concat!(env!("CARGO_MANIFEST_DIR"), "/../../build");
    std::fs::create_dir_all(build).ok();
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let config =
        Chip::model_config().with_inner(|c| c.enable_tracing(Some(Waveform::Vcd)));
    let mut chip = runtime.create_model::<Chip>(&config)?;
    let mut trace: TraceFile<'_> = chip.open_trace(format!("{build}/ferisc.vcd"));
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
