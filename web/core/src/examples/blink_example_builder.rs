//! The first program.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::program_sources::BLINK_RS;
use crate::blink::blink;
use ferisc::config::Pins;

/// Builds the example `blink`.
pub struct BlinkExampleBuilder;

impl ExampleBuilder for BlinkExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "blink",
            title: "Blink (first program)",
            about: "One state machine toggles GPIO 8. Edit the call (blink(8)) or CLKDIV: the \
                 waveform follows, and the check, a reference waveform of GPIO 8, says where the \
                 pin left it. Accept takes the new waveform as the reference.",
            machines: vec![ExampleMachine {
                state_machine: 0,
                program: ExampleProgram::Rust {
                    title: "blink",
                    source: BLINK_RS,
                    call: "blink(32)",
                    built: blink(32),
                },
                clkdiv: 3,
                pins: Pins {
                    set_base: 8,
                    ..Pins::default()
                },
                start_up: &[],
            }],
            pads: vec![],
            tx: vec![],
            run_cycles: 2000,
            rows: vec![8],
            decoders: vec![],
            device: None,
            checks: vec![ExampleCheck::Wave {
                row: 8,
                expect: reference_wave(),
            }],
            experiments: vec![],
        }
    }
}

/// High 123 cycles after the start, then 128 cycles a level: no protocol to
/// decode, so the pin is held to a waveform.
fn reference_wave() -> String {
    let levels = (0..15).map(|index| format!("{} 128", index % 2));
    std::iter::once("1 123".to_string())
        .chain(levels)
        .collect::<Vec<_>>()
        .join(", ")
}
