//! All four state machines at work.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::example_pad::ExamplePad;
use super::experiment::Experiment;
use super::program_sources::{I2C_RS, SPI_RS, UART_RS, WS2812_RS};
use super::tx_queue::TxQueue;
use ferisc::config::Pins;
use ferisc::programs::{i2c, spi, uart, ws2812};
use serde_json::json;

/// Builds the example `four`.
pub struct FourExampleBuilder;

impl ExampleBuilder for FourExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "four",
            title: "Four protocols at once",
            about: "All four state machines at work on one chip, each with its own program and \
                 clock: SM0 sends 'hello' as a UART on GPIO 8, SM1 lights three WS2812 LEDs on \
                 GPIO 9, SM2 is an SPI master on GPIO 10 and 11 (MISO wired to MOSI), SM3 writes \
                 and reads an EEPROM over I2C on GPIO 0 and 1. A decoder reads each line, and \
                 each check is one protocol: break one program and only its check goes red.",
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
                        title: "ws2812::tx",
                        source: WS2812_RS,
                        call: "tx(3, 4, 3)",
                        built: ws2812::tx(3, 4, 3),
                    },
                    clkdiv: 7,
                    pins: Pins {
                        side_base: 9,
                        ..Pins::default()
                    },
                    start_up: &[],
                },
                ExampleMachine {
                    state_machine: 2,
                    program: ExampleProgram::Rust {
                        title: "spi::master",
                        source: SPI_RS,
                        call: "master(2, 2, 8)",
                        built: spi::master(2, 2, 8),
                    },
                    clkdiv: 1,
                    pins: Pins {
                        out_base: 11,
                        side_base: 10,
                        in_base: 12,
                        ..Pins::default()
                    },
                    start_up: &[],
                },
                ExampleMachine {
                    state_machine: 3,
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
            ],
            pads: vec![
                ExamplePad::Wire {
                    gpio: 12,
                    source: 11,
                },
                ExamplePad::Bus { gpio: 0, bus: 0 },
                ExamplePad::Bus { gpio: 1, bus: 1 },
            ],
            tx: vec![
                TxQueue {
                    state_machine: 0,
                    words: b"hello".map(u32::from).to_vec(),
                },
                TxQueue {
                    state_machine: 1,
                    words: vec![
                        ws2812::rgb(255, 0, 0),
                        ws2812::rgb(0, 255, 0),
                        ws2812::rgb(0, 0, 255),
                    ],
                },
                TxQueue {
                    state_machine: 2,
                    words: vec![0xA5 << 24, 0x3C << 24, 0x81 << 24],
                },
                TxQueue {
                    state_machine: 3,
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
                },
            ],
            run_cycles: 10000,
            rows: vec![8, 9, 10, 11, 0, 1],
            decoders: vec![
                json!({"type": "uart", "rx": 8, "bit": 16}),
                json!({"type": "ws2812", "line": 9}),
                json!({"type": "spi", "sck": 10, "mosi": 11, "miso": 112, "mode": "0", "bits": 8}),
                json!({"type": "i2c", "scl": 1, "sda": 0}),
            ],
            device: Some(
                json!({"type": "i2c-eeprom", "sda": 0, "scl": 1, "address": 0x50, "data": "'ferisc'"}),
            ),
            checks: vec![
                ExampleCheck::Frames {
                    decoder: 0,
                    expect: "'hello'".into(),
                },
                ExampleCheck::Frames {
                    decoder: 1,
                    expect: "0x00ff00 0xff0000 0x0000ff".into(),
                },
                ExampleCheck::Timing {
                    row: 9,
                    expect: "T0H, T1H: high 250ns..950ns; T0L, T1L: low 300ns..1us".into(),
                },
                ExampleCheck::Frames {
                    decoder: 2,
                    expect: "0xa5 0x3c 0x81".into(),
                },
                ExampleCheck::Frames {
                    decoder: 3,
                    expect: "0xa0 0 'H' 0xa0 0 0xa1 'He'".into(),
                },
                ExampleCheck::Rx {
                    state_machine: 2,
                    field: "low",
                    expect: "0xa5 0x3c 0x81".into(),
                },
                ExampleCheck::Memory {
                    expect: "'Herisc'".into(),
                },
            ],
            experiments: vec![
                Experiment::Late {
                    state_machine: 1,
                    look: "Only SM1's timing check goes red: its low phases are one step longer, \
                         out of the WS2812 datasheet's limits (the colours still decode here; a \
                         real LED may not). SM0, SM2 and SM3 keep their timing: each state \
                         machine has its own program and clock divider, one cannot make another \
                         late.",
                },
                Experiment::Set {
                    title: "EEPROM at another address",
                    values: json!({"device.address": 0x51}),
                    look: "Only SM3's checks go red: nobody acknowledges 0x50, the reads give 0xff \
                         and the memory keeps 'ferisc'. The UART, the LEDs and SPI do not notice.",
                },
            ],
        }
    }
}
