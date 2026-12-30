//! WS2812 LEDs.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::experiment::Experiment;
use super::program_sources::WS2812_RS;
use super::tx_queue::TxQueue;
use ferisc::config::Pins;
use ferisc::programs::ws2812;
use serde_json::json;

/// Builds the example `ws2812`.
pub struct Ws2812ExampleBuilder;

impl ExampleBuilder for Ws2812ExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "ws2812",
            title: "WS2812 LEDs (NeoPixel)",
            about: "ws2812::tx on SM0, data on GPIO 8, CLKDIV 7: a 1.33 us bit, 0.40 us high for a \
                 0, 0.93 us for a 1. Three LEDs: red, green, blue. The timing check holds every \
                 bit to the datasheet's limits: make the program faster or slower and it says \
                 which bit leaves them.",
            machines: vec![ExampleMachine {
                state_machine: 0,
                program: ExampleProgram::Rust {
                    title: "ws2812::tx",
                    source: WS2812_RS,
                    call: "tx(3, 4, 3)",
                    built: ws2812::tx(3, 4, 3),
                },
                clkdiv: 7,
                pins: Pins {
                    side_base: 8,
                    ..Pins::default()
                },
                start_up: &[],
            }],
            pads: vec![],
            tx: vec![TxQueue {
                state_machine: 0,
                words: vec![
                    ws2812::rgb(255, 0, 0),
                    ws2812::rgb(0, 255, 0),
                    ws2812::rgb(0, 0, 255),
                ],
            }],
            run_cycles: 6000,
            rows: vec![8],
            decoders: vec![json!({"type": "ws2812", "line": 8})],
            device: None,
            checks: vec![
                ExampleCheck::Frames {
                    decoder: 0,
                    expect: "0x00ff00 0xff0000 0x0000ff".into(),
                },
                ExampleCheck::Timing {
                    row: 8,
                    expect: DATASHEET_TIMING.into(),
                },
                ExampleCheck::Contract {
                    state_machine: 0,
                    program: ws2812::tx(3, 4, 3),
                },
            ],
            experiments: vec![Experiment::Late {
                state_machine: 0,
                look: "The contract refuses the program, and the timing rules show which \
                         pulses leave the datasheet's limits.",
            }],
        }
    }
}

/// WS2812B: T0H 0.4 us, T1H 0.8 us, T0L 0.85 us, T1L 0.45 us, each ± 150 ns;
/// a bit 1.25 us ± 600 ns.
const DATASHEET_TIMING: &str =
    "T0H, T1H: high 250ns..950ns; T0L, T1L: low 300ns..1us; bit: period = 1.25us ± 600ns";
