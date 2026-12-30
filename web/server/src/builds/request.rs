//! What the page asks to build.

use serde::Deserialize;

// The names of both types are in the errors of a request that does not read.

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Request {
    /// A file of `#[program]` functions.
    pub source: String,
    /// The program to build: `tx(8)`.
    pub call: String,
    #[serde(default)]
    pub clkdiv: u16,
    #[serde(default)]
    pub pins: Pins,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Pins {
    pub out_base: u8,
    pub set_base: u8,
    pub side_base: u8,
    pub in_base: u8,
    pub jmp_pin: u8,
}

impl Request {
    /// The longest source.
    pub const MAX_SOURCE_BYTES: usize = 256 * 1024;

    /// The smallest program, to compile a worker's dependencies.
    pub fn warm_up() -> Self {
        let source = "use ferisc::prelude::*;\n#[program(set_count = 1)]\nfn warm() {\n    \
                      loop {\n        set(pins, 1);\n    }\n}\n";
        Request {
            source: source.to_string(),
            call: "warm()".to_string(),
            clkdiv: 0,
            pins: Pins::default(),
        }
    }

    /// What the built program takes: the clock divider, then the pins (see
    /// template/main.rs).
    pub fn to_arguments(&self) -> [String; 6] {
        let pins = self.pins;
        let bases = [
            pins.out_base,
            pins.set_base,
            pins.side_base,
            pins.in_base,
            pins.jmp_pin,
        ];
        let [out_base, set_base, side_base, in_base, jmp_pin] = bases.map(|pin| pin.to_string());
        [
            self.clkdiv.to_string(),
            out_base,
            set_base,
            side_base,
            in_base,
            jmp_pin,
        ]
    }
}
