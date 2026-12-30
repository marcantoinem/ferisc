//! The pads around an example's chip.

use crate::chip::PadMode;
use serde_json::{Value, json};

/// What an input pad reads, but for a pull-up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExamplePad {
    /// The level of the output of GPIO `source`.
    Wire {
        gpio: u8,
        source: u8,
    },
    /// An open-drain bus with a pull-up, by its number.
    Bus {
        gpio: u8,
        bus: u8,
    },
    /// A square wave.
    Clock {
        gpio: u8,
        half_cycles: u32,
        phase_cycles: u32,
    },
    Low {
        gpio: u8,
    },
}

impl ExamplePad {
    pub fn to_value(self) -> Value {
        let (gpio, mode, source, half, phase) = match self {
            ExamplePad::Wire { gpio, source } => (gpio, PadMode::Wire, source, 0, 0),
            ExamplePad::Bus { gpio, bus } => (gpio, PadMode::Bus, bus, 0, 0),
            ExamplePad::Clock {
                gpio,
                half_cycles,
                phase_cycles,
            } => (gpio, PadMode::Clock, 0, half_cycles, phase_cycles),
            ExamplePad::Low { gpio } => (gpio, PadMode::Low, 0, 0, 0),
        };
        json!({
            "gpio": gpio, "mode": mode.as_name(), "source": source, "half": half, "phase": phase,
        })
    }
}
