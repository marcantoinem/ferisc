//! An Ethernet receiver fed by the board.

use super::ethernet_frame::EthernetFrame;
use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::example_pad::ExamplePad;
use super::experiment::Experiment;
use super::program_sources::ETHERNET_RS;
use ferisc::config::Pins;
use ferisc::programs::ethernet;
use serde_json::json;

/// Builds the example `ethernet-rx`.
pub struct EthernetRxExampleBuilder;

impl ExampleBuilder for EthernetRxExampleBuilder {
    fn build(&self) -> Example {
        let frame = EthernetFrame::example();
        Example {
            id: "ethernet-rx",
            title: "10BASE-T receiver, fed by the board",
            about: "ethernet::rx alone on SM0, on input GPIO 12. There is no transmitter and no \
                 Ethernet device: the Bits device plays the frame as Manchester bytes, 6 cycles \
                 per bit, with the preamble, the start of frame and the CRC-32 typed in as words. \
                 RX FIFO 0 returns the frame, its CRC, then the bit count. A receiver for a \
                 protocol the simulator does not know is tested this way: its bits in a line code \
                 as the stimulus, the words it must give as the check.",
            machines: vec![ExampleMachine {
                state_machine: 0,
                program: ExampleProgram::Rust {
                    title: "ethernet::rx",
                    source: ETHERNET_RS,
                    call: "rx(0, 0)",
                    built: ethernet::rx(0, 0),
                },
                clkdiv: 0,
                pins: Pins {
                    in_base: 12,
                    ..Pins::default()
                },
                start_up: &[],
            }],
            pads: vec![ExamplePad::Low { gpio: 12 }],
            tx: vec![],
            run_cycles: 2500,
            rows: vec![112],
            decoders: vec![
                json!({"type": "line", "line": 112, "bit": 6, "code": "manchester", "bits": 8, "order": "lsb first"}),
            ],
            device: Some(json!({
                "type": "line", "pin": 12, "bit": 6, "code": "manchester", "bits": 8,
                "order": "lsb first", "idle": "low", "data": frame.to_wire_text(),
            })),
            checks: vec![
                ExampleCheck::Frames {
                    decoder: 0,
                    expect: frame.to_wire_text(),
                },
                ExampleCheck::Rx {
                    state_machine: 0,
                    field: "word",
                    expect: frame.to_received_text("0"),
                },
            ],
            experiments: vec![Experiment::Set {
                title: "One bit flipped on the wire",
                values: json!({"device.data": frame.with_flipped_bit().to_wire_text()}),
                look: "The first byte of the frame is 0x04 instead of 0x05, the FCS unchanged: \
                         RX FIFO 0 shows the changed word, and the FCS word no longer is the \
                         CRC-32 of the frame, as a receiving MAC would find.",
            }],
        }
    }
}
