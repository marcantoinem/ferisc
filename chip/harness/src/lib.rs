//! The simulated chip and what surrounds it in a whole-chip test.
//!
//! - [`Chip`] is the Verilator model of the RTL in the repository's `chip/`,
//!   seen from its pads.
//! - [`Harness`] is the host: it clocks a [`Chip`] and speaks the SPI
//!   protocol of `docs/host-interface.md`.
//! - [`Pair`] runs a spare copy of a program on a second state machine
//!   (`docs/spare-copy.md`).
//! - [`UsbHost`], [`MdioPhy`] and [`JoybusPad`] are devices to connect to the
//!   pads; [`TapState`] is the part that JTAG devices share.
//! - [`Probe`] picks a pad to record, and [`Sigrok`] reads a recording with
//!   decoders that share no code with ferisc.
//! - [`LineCode`], [`ManchesterCode`], [`Crc`] and [`BitOrder`] are the
//!   reference model of the line coder.
//!
//! # Examples
//!
//! ```no_run
//! use ferisc::config::Pins;
//! use ferisc::programs::uart;
//! use ferisc_harness::{Chip, Harness, Probe, Reg, Sigrok};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! Harness::with_chip(|mut h| {
//!     let program = uart::tx(8);
//!     h.load(&program);
//!     h.configure_at(0, &program, uart::step_hz(115_200, 8), Pins::default());
//!     let line = h.capture(vec![Probe::output(0)]);
//!     h.write(Reg::txf(0), u32::from(b'h'));
//!     h.enable(0b0001);
//!     h.ticks(6_000);
//!     let hz = Chip::CLOCK_HZ;
//!     let stack = "uart:rx=0:baudrate=115200";
//!     let read = Sigrok::decode("hello", &line.borrow(), hz, stack, "uart=rx-data");
//!     assert_eq!(read, ["68"]);
//! })
//! # }
//! ```

mod chip;
mod device;
mod host;
mod judge;
mod line;
mod spare;
mod usb;

pub use chip::Chip;
pub use device::{JoybusPad, MdioFrame, MdioPhy, TapState};
pub use host::{External, Harness, Monitor, Probe, Reg, SmSetup, SpiTiming};
pub use judge::Sigrok;
pub use line::{BitOrder, CanFrame, Crc, LineCode, ManchesterCode, StuffRule};
pub use spare::{Pair, SpareError};
pub use usb::{UsbHost, UsbPacket};
