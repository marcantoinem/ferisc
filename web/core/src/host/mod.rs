//! The host, as the RP2350 of the demo board: the SPI protocol of
//! docs/host-interface.md in single mode, a port of `crates/ferisc-harness`.

mod host_controller;
mod register;

pub use host_controller::HostController;
pub use register::Register;
