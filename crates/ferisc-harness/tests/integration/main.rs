//! Whole-chip tests: every test talks to ferisc only through its pads and the
//! host SPI protocol, exactly as the demo board's RP2350 would.

mod bench;

mod execution;
mod fifo_link;
mod fifos;
mod first_programs;
mod host_port;
mod memory;
mod wait_timeout;
