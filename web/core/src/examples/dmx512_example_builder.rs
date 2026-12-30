//! A lighting controller.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::program_sources::DMX512_RS;
use super::tx_queue::TxQueue;
use ferisc::config::Pins;
use ferisc::programs::dmx512;
use serde_json::json;

/// Builds the example `dmx512`.
pub struct Dmx512ExampleBuilder;

impl ExampleBuilder for Dmx512ExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "dmx512",
            title: "DMX512 lighting controller",
            about: "dmx512::tx on SM0 sends packets on GPIO 8 at 250 kbit/s (CLKDIV 59, 1 us \
                 steps): a break, a mark after break, the start code, then the slots, 8N2. The \
                 host queues the slot count minus one, then the slots. The UART decoder reads the \
                 slots; the break shows as a frame with no stop bit.",
            machines: vec![ExampleMachine {
                state_machine: 0,
                program: ExampleProgram::Rust {
                    title: "dmx512::tx",
                    source: DMX512_RS,
                    call: "tx()",
                    built: dmx512::tx(),
                },
                clkdiv: 59,
                pins: Pins {
                    out_base: 8,
                    set_base: 8,
                    ..Pins::default()
                },
                start_up: &["set pins, 1"],
            }],
            pads: vec![],
            tx: vec![TxQueue {
                state_machine: 0,
                words: vec![4, 0x00, 0xFF, 0x80, 0x10, 0x01],
            }],
            run_cycles: 25000,
            rows: vec![8],
            decoders: vec![json!({"type": "uart", "rx": 8, "bit": 240})],
            device: None,
            checks: vec![
                // The break is a frame with an error; then the start code and the slots.
                ExampleCheck::Frames {
                    decoder: 0,
                    expect: "0 0 0xff 0x80 0x10 1".into(),
                },
                ExampleCheck::Timing {
                    row: 8,
                    expect: BIT_TIMING.into(),
                },
            ],
            experiments: vec![],
        }
    }
}

/// The break is the longest low; a bit is 4 us (250 kbit/s).
const BIT_TIMING: &str =
    "break: longest low >= 88us; bit: shortest low = 4us ± 2%; shortest high >= 4us";
