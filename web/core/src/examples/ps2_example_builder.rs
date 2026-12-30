//! A PS/2 receiver.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::program_sources::PS2_RS;
use ferisc::config::Pins;
use ferisc::programs::ps2;
use serde_json::json;

/// Builds the example `ps2`.
pub struct Ps2ExampleBuilder;

impl ExampleBuilder for Ps2ExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "ps2",
            title: "PS/2 keyboard receiver",
            about: "ps2::rx on SM0: DATA on input GPIO 8, CLK on GPIO 9, CLKDIV 239 (4 us steps). \
                 The test bench's keyboard sends scan code 0x1C (A pressed) when the run starts; \
                 the frame lands in RX FIFO 0 as 11 bits: start, the byte from bit 1, parity, \
                 stop.",
            machines: vec![ExampleMachine {
                state_machine: 0,
                program: ExampleProgram::Rust {
                    title: "ps2::rx",
                    source: PS2_RS,
                    call: "rx()",
                    built: ps2::rx(),
                },
                clkdiv: 239,
                pins: Pins {
                    in_base: 8,
                    ..Pins::default()
                },
                start_up: &[],
            }],
            pads: vec![],
            tx: vec![],
            run_cycles: 70000,
            rows: vec![108, 109],
            decoders: vec![json!({"type": "ps2", "data": 108, "clock": 109})],
            device: Some(json!({"type": "ps2", "data": 8, "clock": 9, "bytes": "0x1c"})),
            checks: vec![
                ExampleCheck::Frames {
                    decoder: 0,
                    expect: "0x1c".into(),
                }, // Start, the byte from bit 1, odd parity, stop.
                ExampleCheck::Rx {
                    state_machine: 0,
                    field: "word",
                    expect: "0x438".into(),
                },
            ],
            experiments: vec![],
        }
    }
}
