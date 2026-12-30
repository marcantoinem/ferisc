//! An infrared receiver.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::experiment::Experiment;
use super::program_sources::NEC_RS;
use ferisc::config::Pins;
use ferisc::programs::nec;
use serde_json::json;

/// Builds the example `nec`.
pub struct NecExampleBuilder;

impl ExampleBuilder for NecExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "nec",
            title: "NEC infrared remote receiver",
            about: "nec::rx on SM0 reads an IR receiver's output on input GPIO 8 (low during a \
                 burst). Time is scaled down 84 times so a frame takes 0.1 s to simulate, not 8 \
                 s: CLKDIV 49 and a 400-cycle unit instead of 4218 and 562.5 us. The test bench's \
                 remote sends a frame when the run starts; RX FIFO 0 gets address, ~address, \
                 command, ~command from bit 0.",
            machines: vec![ExampleMachine {
                state_machine: 0,
                program: ExampleProgram::Rust {
                    title: "nec::rx",
                    source: NEC_RS,
                    call: "rx()",
                    built: nec::rx(),
                },
                clkdiv: 49,
                pins: Pins {
                    in_base: 8,
                    jmp_pin: 8,
                    ..Pins::default()
                },
                start_up: &[],
            }],
            pads: vec![],
            tx: vec![],
            run_cycles: 60000,
            rows: vec![108],
            decoders: vec![],
            device: Some(json!({"type": "nec", "pin": 8, "unit": 400})),
            checks: vec![
                // The address, its inverse, the command, its inverse, from bit 0.
                ExampleCheck::Rx {
                    state_machine: 0,
                    field: "word",
                    expect: "0xf708fb04".into(),
                },
            ],
            experiments: vec![Experiment::Set {
                title: "Another button",
                values: json!({"device.command": 0x10}),
                look: "The command byte and its inverse change in the RX FIFO word.",
            }],
        }
    }
}
