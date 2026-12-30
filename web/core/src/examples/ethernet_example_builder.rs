//! Ethernet, sent and received.

use super::ethernet_frame::EthernetFrame;
use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::example_pad::ExamplePad;
use super::program_sources::ETHERNET_RS;
use super::tx_queue::TxQueue;
use ferisc::asm::Listing;
use ferisc::config::Pins;
use ferisc::programs::ethernet;
use serde_json::json;

/// Builds the example `ethernet`.
pub struct EthernetExampleBuilder;

impl ExampleBuilder for EthernetExampleBuilder {
    fn build(&self) -> Example {
        let frame = EthernetFrame::example();
        Example {
            id: "ethernet",
            title: "10BASE-T Ethernet, transmitter to receiver",
            about: "ethernet::tx on SM0 drives TD+ and TD- on GPIO 8 and 9 (Manchester, 10 Mbit/s \
                 at 60 MHz: 6 cycles per bit). The board wires TD+ to input GPIO 12, the \
                 receiver's comparator, read by ethernet::rx on SM1. The host queues the bit \
                 count minus one, then a 16-byte frame; RX FIFO 1 returns the frame, its CRC-32, \
                 then the bit count. There is no Ethernet decoder: the Bits decoder reads TD+ as \
                 Manchester bytes, so the first check is the frame as it is on the wire, preamble \
                 and CRC included.",
            machines: vec![
                ExampleMachine {
                    state_machine: 0,
                    program: ExampleProgram::Assembler {
                        title: "ethernet::tx (listing)",
                        text: Listing::from_program(&ethernet::tx()).to_string(),
                    },
                    clkdiv: 0,
                    pins: Pins {
                        out_base: 8,
                        set_base: 8,
                        ..Pins::default()
                    },
                    start_up: &[],
                },
                ExampleMachine {
                    state_machine: 1,
                    program: ExampleProgram::Rust {
                        title: "ethernet::rx",
                        source: ETHERNET_RS,
                        call: "rx(1, 0)",
                        built: ethernet::rx(1, 0),
                    },
                    clkdiv: 0,
                    pins: Pins {
                        in_base: 12,
                        ..Pins::default()
                    },
                    start_up: &[],
                },
            ],
            pads: vec![ExamplePad::Wire {
                gpio: 12,
                source: 8,
            }],
            tx: vec![TxQueue {
                state_machine: 0,
                words: frame.to_tx_words(),
            }],
            run_cycles: 2500,
            rows: vec![8, 9, 112],
            decoders: vec![
                json!({"type": "line", "line": 8, "bit": 6, "code": "manchester", "bits": 8, "order": "lsb first"}),
            ],
            device: None,
            checks: vec![
                ExampleCheck::Frames {
                    decoder: 0,
                    expect: frame.to_wire_text(),
                },
                ExampleCheck::Rx {
                    state_machine: 1,
                    field: "word",
                    expect: frame.to_received_text(PULSE_AFTER_FRAME),
                },
            ],
            experiments: vec![],
        }
    }
}

/// What the receiver has left over: the transmitter ends with a pulse.
const PULSE_AFTER_FRAME: &str = "0x80000000";
