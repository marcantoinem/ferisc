//! The simulated chip and what surrounds it in a whole-chip test.
//!
//! - [`Chip`] is the Verilator model of the RTL in the repository's `src/`,
//!   seen from its pads.
//! - [`Harness`] is the host: it clocks a [`Chip`] and speaks the SPI
//!   protocol of `docs/host-interface.md`.
//! - [`Pair`] runs a spare copy of a program on a second state machine
//!   (`docs/spare-copy.md`).
//! - [`UsbHost`] is a device to connect to the pads: a low-speed USB host.
//! - [`LineCode`], [`ManchesterCode`], [`Crc`] and [`BitOrder`] are the
//!   reference model of the line coder.
//!
//! # Examples
//!
//! ```no_run
//! use ferisc::config::Pins;
//! use ferisc::programs::uart;
//! use ferisc_harness::{Chip, Harness, Reg};
//! use marlin::spade::prelude::*;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
//! let mut h = Harness::new(runtime.create_model::<Chip>(&Chip::model_config())?);
//! let program = uart::tx(8);
//! h.load(&program);
//! h.configure_at(0, &program, uart::step_hz(115_200, 8), Pins::default());
//! h.write(Reg::txf(0), u32::from(b'h'));
//! h.enable(0b0001);
//! h.ticks(6_000);
//! # Ok(())
//! # }
//! ```

mod chip;
mod host;
mod line;
mod spare;
mod usb;

pub use chip::Chip;
pub use host::{External, Harness, Monitor, Reg, SmSetup, SpiTiming};
pub use line::{BitOrder, Crc, LineCode, ManchesterCode, StuffRule};
pub use spare::{Pair, SpareError};
pub use usb::{UsbHost, UsbPacket};
