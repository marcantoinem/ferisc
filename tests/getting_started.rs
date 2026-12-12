//! The example of docs/getting-started.md: a program written in Rust, loaded
//! and run on the simulated chip through the host SPI port, its pin checked
//! against what a UART receiver would read. Keep the two in step.

use ferisc::config::Pins;
use ferisc::prelude::*;
use ferisc::{instr, programs};
use ferisc_test::Chip;
use ferisc_test::harness::{Harness, reg};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// 8N1 UART transmitter, 8 steps per bit.
#[program(out_count = 1, set_count = 1)]
fn uart_tx() {
    loop {
        pull(); // wait for a byte from the host
        set(pins, 0).delay(6); // start bit
        x = 7;
        for _ in 0..=x {
            shift_out(pins, 1).delay(6); // 8 data bits, least significant first
        }
        set(pins, 1).delay(6); // stop bit
    }
}

#[test]
fn hello_uart() -> Result<(), Box<dyn std::error::Error>> {
    let program = uart_tx();
    print!("{program}"); // the listing: `cargo test --test getting_started -- --nocapture`

    // The chip, as the Verilator model of the Spade RTL.
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::new(runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?);

    // Record GPIO 8 (`uo_out` bit 0) at every clock.
    let line = Rc::new(RefCell::new(Vec::new()));
    let sink = line.clone();
    h.monitor = Some(Box::new(move |chip: &Chip<'_>, _| sink.borrow_mut().push(chip.uo_out & 1 == 1)));

    // What the host does, all through the SPI port: load the program,
    // configure SM0 for 115,200 baud with TX on GPIO 8, idle the line high,
    // queue two bytes, start the state machine.
    h.load(&program);
    let pins = Pins { out_base: 8, set_base: 8, ..Pins::default() };
    h.configure_at(0, &program, programs::uart::step_hz(115_200, 8), pins);
    h.exec(0, instr!(set(pins, 1)));
    h.write(reg::txf(0), u32::from(b'h'));
    h.write(reg::txf(0), u32::from(b'i'));
    h.enable(0b0001);
    h.ticks(2 * 10 * 521 + 200);

    // Read the line back as a UART receiver would: find each start edge,
    // then sample the middle of every bit.
    let line = line.borrow();
    let bit = 60_000_000.0 / 115_200.0; // 520.8 clocks
    let mut bytes = Vec::new();
    let mut i = 1;
    while let Some(edge) = (i..line.len()).find(|&k| line[k - 1] && !line[k]) {
        let at = |n: f64| line[edge + ((n + 0.5) * bit) as usize];
        assert!(!at(0.0) && at(9.0), "start and stop bits");
        bytes.push((1..=8).fold(0u8, |v, n| v | u8::from(at(f64::from(n))) << (n - 1)));
        i = edge + (9.5 * bit) as usize;
        if bytes.len() == 2 {
            break;
        }
    }
    assert_eq!(bytes, b"hi");
    Ok(())
}
