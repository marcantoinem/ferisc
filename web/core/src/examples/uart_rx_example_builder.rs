//! A UART receiver fed by the board.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::experiment::Experiment;
use super::program_sources::UART_RS;
use ferisc::config::Pins;
use ferisc::programs::uart;
use serde_json::json;

/// Builds the example `uart-rx`.
pub struct UartRxExampleBuilder;

impl ExampleBuilder for UartRxExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "uart-rx",
            title: "UART receiver, fed by the board",
            about: "uart::rx on SM0 reads input GPIO 8 at 16 cycles per bit. The test bench's UART \
                 sender plays 'hi ferisc' on GPIO 8 when the run starts; each byte arrives in \
                 bits 31..24 of an RX FIFO 0 word, and the UART decoder shows the line.",
            machines: vec![ExampleMachine {
                state_machine: 0,
                program: ExampleProgram::Rust {
                    title: "uart::rx",
                    source: UART_RS,
                    call: "rx(8, 4)",
                    built: uart::rx(8, 4),
                },
                clkdiv: 1,
                pins: Pins {
                    in_base: 8,
                    jmp_pin: 8,
                    ..Pins::default()
                },
                start_up: &[],
            }],
            pads: vec![],
            tx: vec![],
            run_cycles: 2000,
            rows: vec![108],
            decoders: vec![json!({"type": "uart", "rx": 108, "bit": 16})],
            device: Some(json!({"type": "uart", "pin": 8, "bit": 16, "data": "'hi ferisc'"})),
            checks: vec![ExampleCheck::Rx {
                state_machine: 0,
                field: "top",
                expect: "'hi ferisc'".into(),
            }],
            experiments: vec![
                Experiment::Set {
                    title: "Sender 1 cycle a bit fast",
                    values: json!({"device.bit": 15}),
                    look: "15 cycles a bit instead of 16, only 6 %, but it adds up: by the stop \
                         bit the receiver samples 9 cycles off, past the middle of the bit, and \
                         RX FIFO 0 shows other bytes. A UART link takes about 4 % in all.",
                },
                Experiment::Set {
                    title: "Sender 1 cycle a bit slow",
                    values: json!({"device.bit": 17}),
                    look: "17 cycles a bit: the same drift the other way. Some bytes still come \
                         through, the rest are misread or lost.",
                },
            ],
        }
    }
}
