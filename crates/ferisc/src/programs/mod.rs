//! Ready-made protocol programs, written with the Rust frontend: one module
//! per protocol.
//!
//! Timing is counted in steps: a state machine executes one step every
//! `CLKDIV + 1` system clock cycles.

pub mod can;
pub mod dmx512;
pub mod ethernet;
pub mod hdlc;
pub mod i2c;
pub mod i2s;
pub mod jtag;
pub mod mil1553;
pub mod nec;
pub mod onewire;
pub mod ps2;
pub mod quadrature;
pub mod spi;
pub mod swd;
pub mod uart;
pub mod usb;
pub mod ws2812;
