//! A quadrature encoder.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::example_pad::ExamplePad;
use super::tx_queue::TxQueue;
use ferisc::asm::Listing;
use ferisc::config::Pins;
use ferisc::programs::quadrature;

/// Builds the example `quadrature`.
pub struct QuadratureExampleBuilder;

impl ExampleBuilder for QuadratureExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "quadrature",
            title: "Quadrature encoder counter",
            about: "quadrature::counter on SM0 reads A on input GPIO 8 and B on GPIO 9, driven here \
                 by two square waves a quarter period apart (A leads B: forward). Each word the \
                 host queues returns the count, offset by 2^31. Queue more words from the host \
                 console (tx 0 0) to read it again.",
            machines: vec![ExampleMachine {
                state_machine: 0,
                program: ExampleProgram::Assembler {
                    title: "quadrature::counter (listing)",
                    text: Listing::from_program(&quadrature::counter()).to_string(),
                },
                clkdiv: 0,
                pins: Pins {
                    in_base: 8,
                    ..Pins::default()
                },
                start_up: &[],
            }],
            pads: vec![
                ExamplePad::Clock {
                    gpio: 8,
                    half_cycles: 80,
                    phase_cycles: 0,
                },
                ExamplePad::Clock {
                    gpio: 9,
                    half_cycles: 80,
                    phase_cycles: 40,
                },
            ],
            tx: vec![TxQueue {
                state_machine: 0,
                words: vec![0],
            }],
            run_cycles: 3000,
            rows: vec![108, 109],
            decoders: vec![],
            device: None,
            checks: vec![],
            experiments: vec![],
        }
    }
}
