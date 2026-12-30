//! An SPI master looped back.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::example_pad::ExamplePad;
use super::program_sources::SPI_RS;
use super::tx_queue::TxQueue;
use ferisc::config::Pins;
use ferisc::programs::spi;
use serde_json::json;

/// Builds the example `spi`.
pub struct SpiExampleBuilder;

impl ExampleBuilder for SpiExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "spi",
            title: "SPI master with MOSI looped to MISO",
            about: "spi::master on SM0: SCK on GPIO 8 (side-set), MOSI on GPIO 9, MISO read on \
                 input GPIO 10, wired to MOSI. Frames of 8 bits go at the top of TX words and \
                 come back at the bottom of RX FIFO 0 words.",
            machines: vec![ExampleMachine {
                state_machine: 0,
                program: ExampleProgram::Rust {
                    title: "spi::master",
                    source: SPI_RS,
                    call: "master(2, 2, 8)",
                    built: spi::master(2, 2, 8),
                },
                clkdiv: 1,
                pins: Pins {
                    out_base: 9,
                    side_base: 8,
                    in_base: 10,
                    ..Pins::default()
                },
                start_up: &[],
            }],
            pads: vec![ExamplePad::Wire {
                gpio: 10,
                source: 9,
            }],
            tx: vec![TxQueue {
                state_machine: 0,
                words: vec![0xA5 << 24, 0x3C << 24, 0x81 << 24],
            }],
            run_cycles: 300,
            rows: vec![8, 9, 110],
            decoders: vec![
                json!({"type": "spi", "sck": 8, "mosi": 9, "miso": 110, "mode": "0", "bits": 8}),
            ],
            device: None,
            checks: vec![
                ExampleCheck::Frames {
                    decoder: 0,
                    expect: "0xa5 0x3c 0x81".into(),
                },
                ExampleCheck::Rx {
                    state_machine: 0,
                    field: "low",
                    expect: "0xa5 0x3c 0x81".into(),
                },
            ],
            experiments: vec![],
        }
    }
}
