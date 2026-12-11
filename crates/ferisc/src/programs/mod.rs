//! Ready-made protocol programs, written with the Rust frontend: one module
//! per protocol.
//!
//! Timing is counted in steps: a state machine executes one step every
//! `CLKDIV + 1` system clock cycles.

pub mod can;
pub mod clock;
pub mod dali;
pub mod dcc;
pub mod dht;
pub mod dmx512;
pub mod ethernet;
pub mod hd44780;
pub mod hdlc;
pub mod i2c;
pub mod i2s;
pub mod ir;
pub mod jtag;
pub mod lin;
pub mod mdio;
pub mod mil1553;
pub mod nec;
pub mod onewire;
pub mod pdm;
pub mod ps2;
pub mod pulse;
pub mod pwm;
pub mod quadrature;
pub mod sent;
pub mod shift_register;
pub mod spi;
pub mod swd;
pub mod tdm;
pub mod uart;
pub mod usb;
pub mod wiegand;
pub mod ws2812;
