//! Both ends of an I2C bus.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::example_pad::ExamplePad;
use super::program_sources::I2C_RS;
use super::tx_queue::TxQueue;
use ferisc::config::Pins;
use ferisc::programs::i2c;
use serde_json::json;

/// Builds the example `i2c`.
pub struct I2cExampleBuilder;

impl ExampleBuilder for I2cExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "i2c",
            title: "I2C controller and target on one chip",
            about: "SM0 is a controller on GPIO 0 (SDA) and 1 (SCL); SM1 is a target at address \
                 0x42 on GPIO 2 and 3, with the START/STOP monitor on SM3. The board joins 0 with \
                 2 and 1 with 3 as open-drain lines with pull-ups. The controller writes 0x10 and \
                 0xA5 to 0x42: RX FIFO 0 gets one word per byte (bit 0 = ACK, 0 when \
                 acknowledged), RX FIFO 1 the bytes.",
            machines: vec![
                ExampleMachine {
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
                },
                ExampleMachine {
                    state_machine: 1,
                    program: ExampleProgram::Rust {
                        title: "i2c::target",
                        source: I2C_RS,
                        call: "target(0x42, 0)",
                        built: i2c::target(0x42, 0),
                    },
                    clkdiv: 0,
                    pins: Pins {
                        out_base: 2,
                        set_base: 2,
                        in_base: 2,
                        jmp_pin: 2,
                        ..Pins::default()
                    },
                    start_up: &["set pins, 0", "set pindirs, 0"],
                },
                ExampleMachine {
                    state_machine: 3,
                    program: ExampleProgram::Rust {
                        title: "i2c::monitor",
                        source: I2C_RS,
                        call: "monitor(0, 2)",
                        built: i2c::monitor(0, 2),
                    },
                    clkdiv: 0,
                    pins: Pins {
                        in_base: 2,
                        jmp_pin: 3,
                        ..Pins::default()
                    },
                    start_up: &[],
                },
            ],
            pads: vec![
                ExamplePad::Bus { gpio: 0, bus: 0 },
                ExamplePad::Bus { gpio: 2, bus: 0 },
                ExamplePad::Bus { gpio: 1, bus: 1 },
                ExamplePad::Bus { gpio: 3, bus: 1 },
            ],
            tx: vec![TxQueue {
                state_machine: 0,
                words: vec![
                    i2c::write(true, 0x42 << 1, false),
                    i2c::write(false, 0x10, false),
                    i2c::write(false, 0xA5, true),
                ],
            }],
            run_cycles: 4000,
            rows: vec![0, 1],
            decoders: vec![json!({"type": "i2c", "scl": 1, "sda": 0})],
            device: None,
            checks: vec![
                // The address with its write bit, then the data, which the target gives.
                ExampleCheck::Frames {
                    decoder: 0,
                    expect: "0x84 0x10 0xa5".into(),
                },
                ExampleCheck::Rx {
                    state_machine: 1,
                    field: "word",
                    expect: "0x10 0xa5".into(),
                },
            ],
            experiments: vec![],
        }
    }
}
