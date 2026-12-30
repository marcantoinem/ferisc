//! The chip as the Rust side sees it: the Verilator model of the real RTL
//! (web/sim/sim.cpp), compiled separately by emscripten. In the page its C
//! API reaches this module as WebAssembly imports (module `chip`, wired in
//! app/ferisc.js).

mod breakpoint;
mod chip_driver;
mod chip_state;
mod host_pins;
mod pad_mode;
mod pad_setup;
#[cfg(target_arch = "wasm32")]
mod wasm_chip_driver;

pub use breakpoint::Breakpoint;
pub use chip_driver::ChipDriver;
pub use chip_state::ChipState;
pub use host_pins::HostPins;
pub use pad_mode::PadMode;
pub use pad_setup::PadSetup;
#[cfg(target_arch = "wasm32")]
pub use wasm_chip_driver::WasmChipDriver;
