//! An I2C controller and an EEPROM.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::example_pad::ExamplePad;
use super::experiment::Experiment;
use super::program_sources::I2C_RS;
use super::tx_queue::TxQueue;
use ferisc::config::Pins;
use ferisc::programs::i2c;
use serde_json::json;

/// Builds the example `i2c-eeprom`.
pub struct I2cEepromExampleBuilder;

impl ExampleBuilder for I2cEepromExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "i2c-eeprom",
            title: "I2C controller and an EEPROM on the board",
            about: "i2c::controller on SM0, SDA on GPIO 0 and SCL on GPIO 1, both open-drain lines \
                 with pull-ups. The board has a 24C02 EEPROM at address 0x50 on them, a model \
                 that answers: it acknowledges, stores what is written and sends what is read, \
                 holding SDA low as a real one does. The host writes 'H' at address 0, then reads \
                 2 bytes from address 0 after a repeated START. RX FIFO 0 gets one word per byte, \
                 the nine SDA levels: the byte, then the ACK (0 when acknowledged). The memory \
                 check is the EEPROM's content after the run.",
            machines: vec![ExampleMachine {
                state_machine: 0,
                program: ExampleProgram::Rust {
                    title: "i2c::controller",
                    source: I2C_RS,
                    call: "controller(4)",
                    built: i2c::controller(4),
                },
                clkdiv: 4,
                pins: Pins::default(),
                start_up: &["set pins, 0", "set pindirs, 0"],
            }],
            pads: vec![
                ExamplePad::Bus { gpio: 0, bus: 0 },
                ExamplePad::Bus { gpio: 1, bus: 1 },
            ],
            tx: vec![TxQueue {
                state_machine: 0,
                words: vec![
                    i2c::write(true, 0x50 << 1, false),
                    i2c::write(false, 0x00, false),
                    i2c::write(false, b'H', true),
                    i2c::write(true, 0x50 << 1, false),
                    i2c::write(false, 0x00, false),
                    i2c::write(true, 0x50 << 1 | 1, false),
                    i2c::read(false, false),
                    i2c::read(true, true),
                ],
            }],
            run_cycles: 10000,
            rows: vec![0, 1],
            decoders: vec![json!({"type": "i2c", "scl": 1, "sda": 0})],
            device: Some(
                json!({"type": "i2c-eeprom", "sda": 0, "scl": 1, "address": 0x50, "data": "'ferisc'"}),
            ),
            checks: vec![
                ExampleCheck::Frames {
                    decoder: 0,
                    expect: "0xa0 0 'H' 0xa0 0 0xa1 'He'".into(),
                }, // Each byte and its ACK bit: the EEPROM acknowledges the written ones, the
                // controller the read ones, but the last.
                ExampleCheck::Rx {
                    state_machine: 0,
                    field: "word",
                    expect: "0x140 0 0x90 0x140 0 0x142 0x90 0xcb".into(),
                },
                ExampleCheck::Memory {
                    expect: "'Herisc'".into(),
                },
            ],
            experiments: vec![Experiment::Set {
                title: "EEPROM at another address",
                values: json!({"device.address": 0x51}),
                look: "Nobody acknowledges 0x50: every byte is NACKed (bit 0 of each RX word \
                         is 1), the reads give 0xff and the memory keeps 'ferisc'.",
            }],
        }
    }
}
