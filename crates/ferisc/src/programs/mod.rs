//! Ready-made protocol programs, written with the Rust frontend: one module
//! per protocol.
//!
//! Timing is counted in steps: a state machine executes one step every
//! `CLKDIV + 1` system clock cycles.

pub mod apa102;
pub mod biss;
pub mod can;
pub mod cec;
pub mod clock;
pub mod dali;
pub mod dcc;
pub mod dht;
pub mod dmx512;
pub mod dshot;
pub mod ethernet;
pub mod hd44780;
pub mod hdlc;
pub mod i2c;
pub mod i2s;
pub mod ir;
pub mod irig;
pub mod jtag;
pub mod lin;
pub mod ltc;
pub mod manchester;
pub mod max7219;
pub mod mdio;
pub mod midi;
pub mod mil1553;
pub mod modbus;
pub mod nec;
pub mod onewire;
pub mod parallel;
pub mod pdm;
pub mod ps2;
pub mod pulse;
pub mod pwm;
pub mod qspi;
pub mod quadrature;
pub mod rs485;
pub mod sbus;
pub mod sdi12;
pub mod sensing;
pub mod sent;
pub mod shift_register;
pub mod smbus;
pub mod spdif;
pub mod spi;
pub mod ssi;
pub mod swd;
pub mod tdm;
pub mod tm1637;
pub mod uart;
pub mod usb;
pub mod wiegand;
pub mod ws2812;
