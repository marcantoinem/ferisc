//! The host side of the chip: clocks, SPI port, registers and programs, like
//! the RP2350 on the Tiny Tapeout demo board.

mod chip_clocker;
mod harness;
mod imem_burst;
mod lane_width;
mod probe;
mod reg;
mod sm_setup;
mod spi_driver;
mod spi_timing;

pub use chip_clocker::{External, Monitor};
pub use harness::Harness;
pub use probe::Probe;
pub use reg::Reg;
pub use sm_setup::SmSetup;
pub use spi_timing::SpiTiming;
