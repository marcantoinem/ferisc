//! A UART looped back.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::example_pad::ExamplePad;
use super::experiment::Experiment;
use super::program_sources::UART_RS;
use super::tx_queue::TxQueue;
use ferisc::config::Pins;
use ferisc::programs::uart;
use serde_json::json;

/// Builds the example `uart`.
pub struct UartExampleBuilder;

impl ExampleBuilder for UartExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "uart",
            title: "UART loopback (uart::tx -> uart::rx)",
            about: "SM0 sends 8N1 bytes on GPIO 8 (uo[0]); the board wires it to input GPIO 8 \
                 (ui[3]), where SM1 receives them. 16 cycles per bit. Each received byte is in \
                 bits 31..24 of an RX FIFO 1 word.",
            machines: vec![
                ExampleMachine {
                    state_machine: 0,
                    program: ExampleProgram::Rust {
                        title: "uart::tx",
                        source: UART_RS,
                        call: "tx(8)",
                        built: uart::tx(8),
                    },
                    clkdiv: 1,
                    pins: Pins {
                        out_base: 8,
                        set_base: 8,
                        ..Pins::default()
                    },
                    start_up: &["set pins, 1"],
                },
                ExampleMachine {
                    state_machine: 1,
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
                },
            ],
            pads: vec![ExamplePad::Wire { gpio: 8, source: 8 }],
            tx: vec![TxQueue {
                state_machine: 0,
                words: b"ferisc!\n".map(u32::from).to_vec(),
            }],
            run_cycles: 1500,
            rows: vec![8, 108],
            decoders: vec![json!({"type": "uart", "rx": 8, "bit": 16})],
            device: None,
            checks: vec![
                ExampleCheck::Frames {
                    decoder: 0,
                    expect: "'ferisc!' 10".into(),
                },
                ExampleCheck::Rx {
                    state_machine: 1,
                    field: "top",
                    expect: "'ferisc!' 10".into(),
                },
                ExampleCheck::Contract {
                    state_machine: 0,
                    program: uart::tx(8),
                },
            ],
            experiments: vec![Experiment::Late {
                state_machine: 0,
                look: "The timing contract refuses the program before it runs, and names the \
                         path where a bit is 9 steps instead of 8. The receiver may still read \
                         the bytes: a step is 2 cycles, the UART has margin. The contract does \
                         not wait for it to break.",
            }],
        }
    }
}
