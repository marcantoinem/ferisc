//! Ready-made protocol programs, written with the Rust frontend: one module
//! per protocol.
//!
//! Timing is counted in steps: a state machine executes one step every
//! `CLKDIV + 1` system clock cycles.

pub mod can;
pub mod ethernet;
pub mod hdlc;
pub mod i2c;
pub mod spi;
pub mod uart;
pub mod usb;
