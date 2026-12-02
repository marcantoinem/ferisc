//! Whole-chip tests: every test talks to ferisc only through its pads and the
//! host SPI protocol, exactly as the demo board's RP2350 would.

use ferisc_test::Chip;
use ferisc_test::asm::assemble;
use ferisc_test::harness::{Harness, ID_VALUE, Pins, Shift, SmSetup, reg};
use marlin::{
    spade::prelude::*,
    verilator::tracing::{TraceFile, Waveform},
};
use snafu::Whatever;
use std::cell::RefCell;
use std::rc::Rc;

fn with_chip(f: impl FnOnce(Harness<'_>)) -> Result<(), Whatever> {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&SpadeModelConfig::default())?;
    f(Harness::new(chip));
    Ok(())
}

#[test]
#[snafu::report]
fn reset_state_and_id() -> Result<(), Whatever> {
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
#[snafu::report]
fn program_memory_roundtrip() -> Result<(), Whatever> {
    with_chip(|mut h| {
        let words: Vec<u32> = (0..32u32).map(|i| (i * 0x1357 + 0x2468) & 0xFFFF).collect();
        h.write_burst(0, &words);
        assert_eq!(h.read_burst(0, 32), words);
        // Configuration registers keep only their defined bits.
        h.write(reg::pinctrl(1), 0xFFFF_FFFF);
        assert_eq!(h.read(reg::pinctrl(1)), 0x0F7F_FFFF);
        h.write(reg::clkdiv(0), 0x1234_5678);
        assert_eq!(h.read(reg::clkdiv(0)), 0x5678);
    })
}

#[test]
#[snafu::report]
fn exec_drives_pins() -> Result<(), Whatever> {
    with_chip(|mut h| {
        h.write(reg::pinctrl(0), Pins { set_base: 2, set_count: 3, ..Pins::default() }.pinctrl());
        let set = |src: &str| assemble(src).unwrap().instructions[0];
        h.exec(0, set("set pindirs, 0b101"));
        assert_eq!(h.uio_oe(), 0b1_0100);
        h.exec(0, set("set pins, 0b111"));
        assert_eq!(h.uio_out(), 0b1_1100);
        // GPIO 8 to 14 are the dedicated outputs.
        h.write(reg::pinctrl(0), Pins { set_base: 12, set_count: 5, ..Pins::default() }.pinctrl());
        h.exec(0, set("set pins, 0b10011"));
        // Bits wrap modulo 16: GPIO 12, 13, 14, 15, 0.
        assert_eq!(h.uo(), 0b011_0000);
        assert_eq!(h.uio_out() & 1, 1);
        assert_eq!(h.read(reg::PADOUT) & 0xFFFF, 0b0011_0000_0001_1101);
    })
}

#[test]
#[snafu::report]
fn x_y_loops_and_fifos() -> Result<(), Whatever> {
    // Pulls a count n, then n + 1 words, and pushes back the last one.
    let program = assemble(
        "
        .wrap_target
            pull
            out y, 32          ; y = n
        loop:
            pull
            mov x, osr
            jmp y-- loop
            mov isr, x
            push
        .wrap
        ",
    )
    .unwrap();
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
#[snafu::report]
fn fifo_order_and_capacity() -> Result<(), Whatever> {
    // Echo: pull a word, push it back.
    let program = assemble("pull\nmov isr, osr\npush").unwrap();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(1, &program, SmSetup::default());
        for w in 0..6u32 {
            h.write(reg::txf(1), 100 + w);
        }
        assert_ne!(h.read(reg::FSTAT) & (1 << 17), 0, "TX FIFO 1 full after 4 words");
        h.enable(0b10);
        h.ticks(40);
        // 4 words fit in TX, the SM moves them to RX (4 deep) while draining.
        let got: Vec<u32> = (0..4).map(|_| h.read(reg::rxf(1))).collect();
        assert_eq!(got, vec![100, 101, 102, 103]);
        assert_eq!(h.read(reg::rxf(1)), 0, "empty RX FIFO reads 0");
    })
}

fn uart_tx_program() -> ferisc_test::asm::Program {
    assemble(
        "
        ; 8N1 UART transmitter, 8 steps per bit, TX on the first SET/OUT pin.
        .wrap_target
            pull
            set pins, 0      [6]   ; start bit (7 + set x below = 8 steps)
            set x, 7
        bitloop:
            out pins, 1      [6]
            jmp x-- bitloop
            set pins, 1      [6]   ; stop bit (7 + pull = 8 steps minimum)
        .wrap
        ",
    )
    .unwrap()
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
#[snafu::report]
fn uart_tx() -> Result<(), Whatever> {
    let program = uart_tx_program();
    let samples = Rc::new(RefCell::new(Vec::new()));
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&SpadeModelConfig::default())?;
    let mut h = Harness::new(chip);

    // TX on GPIO 8 (uo[0]); 2 cycles per step => 16 cycles per bit.
    let pins = Pins { out_base: 8, out_count: 1, set_base: 8, set_count: 1, ..Pins::default() };
    h.load(&program);
    h.configure(2, &program, SmSetup { clkdiv: 1, pins, ..SmSetup::default() });
    h.exec(2, assemble("set pins, 1").unwrap().instructions[0]); // idle high
    assert_eq!(h.uo() & 1, 1);
    for byte in [0x55u32, 0xA3, 0x00, 0xFF] {
        h.write(reg::txf(2), byte);
    }
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push(chip.uo_out & 1 == 1)));
    h.enable(0b100);
    h.ticks(16 * 10 * 4 + 200);
    assert_eq!(decode_uart(&samples.borrow(), 16), vec![0x55, 0xA3, 0x00, 0xFF]);
    Ok(())
}

#[test]
#[snafu::report]
fn uart_rx() -> Result<(), Whatever> {
    let program = assemble(
        "
        ; 8N1 UART receiver, 8 steps per bit, RX on the IN pin, flags framing errors on IRQ 4.
        .wrap_target
        start:
            wait 0 pin 0
            set x, 7          [10]   ; to the middle of bit 0
        bitloop:
            in pins, 1
            jmp x-- bitloop   [6]
            jmp pin good_stop
            irq 4
            wait 1 pin 0
            jmp start
        good_stop:
            push
        .wrap
        ",
    )
    .unwrap();
    with_chip(|mut h| {
        // RX on GPIO 8 = ui_in[3]; 3 cycles per step => 24 cycles per bit.
        let pins = Pins { in_base: 8, ..Pins::default() };
        h.load(&program);
        h.configure(3, &program, SmSetup { clkdiv: 2, jmp_pin: 8, pins, ..SmSetup::default() });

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
#[snafu::report]
fn spi_master_loopback() -> Result<(), Whatever> {
    let program = assemble(
        "
        ; SPI mode 0 master, 8-bit frames: MOSI = OUT pin, SCK = side-set, MISO = IN pin.
        .side_set 1
            out pins, 1   side 0 [1]
            in pins, 1    side 1 [1]
        ",
    )
    .unwrap();
    with_chip(|mut h| {
        // MOSI on GPIO 9 (uo[1]), SCK on GPIO 10 (uo[2]), MISO on GPIO 9 (ui[4]).
        let pins = Pins { out_base: 9, out_count: 1, side_base: 10, in_base: 9, ..Pins::default() };
        let shift = Shift {
            autopush: true,
            autopull: true,
            in_right: false,
            out_right: false,
            push_threshold: 8,
            pull_threshold: 8,
        };
        h.load(&program);
        h.configure(0, &program, SmSetup { pins, shift, ..SmSetup::default() });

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
        h.ticks(200);
        assert_eq!(*edges.borrow(), 32, "8 clocks per byte, then SCK idles low");
        assert_eq!((h.uo() >> 2) & 1, 0, "SCK idles low while stalled on autopull");
        let got: Vec<u32> = (0..4).map(|_| h.read(reg::rxf(0))).collect();
        assert_eq!(got, bytes.to_vec());
    })
}

#[test]
#[snafu::report]
fn irq_handshake_between_machines() -> Result<(), Whatever> {
    // SM0 waits for IRQ 1, then sets pin GPIO 8. SM1 delays, then raises IRQ 1.
    let waiter = assemble("wait 1 irq 1\nset pins, 1\nhang: jmp hang").unwrap();
    let raiser = assemble("set x, 20\nloop: jmp x-- loop\nirq 1\nhang: jmp hang").unwrap();
    with_chip(|mut h| {
        let mut both = waiter.instructions.clone();
        let offset = both.len() as u16;
        // Relocate the raiser after the waiter: its jumps are absolute.
        for &i in &raiser.instructions {
            let relocated = if i >> 13 == 0 { i + offset } else { i };
            both.push(relocated);
        }
        let words: Vec<u32> = both.iter().map(|&i| u32::from(i)).collect();
        h.write_burst(0, &words);
        h.write(reg::pinctrl(0), Pins { set_base: 8, set_count: 1, ..Pins::default() }.pinctrl());
        // SM1 starts at its own code.
        h.exec(1, offset); // jmp offset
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
#[snafu::report]
fn waveform() -> Result<(), Whatever> {
    // Keeps a VCD of the UART transmitter for Surfer (`make waveform`).
    std::fs::create_dir_all("build").ok();
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let config = SpadeModelConfig::default().with_inner(|c| c.enable_tracing(Some(Waveform::Vcd)));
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
