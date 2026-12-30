//! The logic of the browser simulator, compiled to `wasm32-unknown-unknown`:
//! the assembler, the host that talks SPI to the chip, the board around it,
//! the test bench, the protocol decoders and devices, the console, and the
//! example setups. The page keeps the DOM and the drawing.
//!
//! The chip itself is the Verilator model in `web/sim`, a second wasm
//! module: a [`ChipDriver`] stands for it, its C API coming in as imports in
//! the page. Nothing here models the chip.
//!
//! A [`Simulator`] answers the page's requests, in JSON; a [`BuildAnswer`] is
//! a program as the page takes it, which the build server (`web/server`)
//! prints too. In the page, `fw_call` runs one request.

#[cfg(target_arch = "wasm32")]
mod abi;
mod answer;
mod bench;
mod blink;
mod board;
mod catalog;
mod chip;
mod coding;
mod contract;
mod decoder;
mod device;
mod examples;
mod host;
mod json_object;
mod request_router;
mod rules;
mod simulator;
mod trace;
mod words;

pub use answer::BuildAnswer;
pub use chip::{Breakpoint, ChipDriver, ChipState, HostPins, PadMode, PadSetup};
pub use simulator::Simulator;
