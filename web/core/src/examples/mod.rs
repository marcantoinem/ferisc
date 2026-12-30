//! Example setups for the simulator, built from the programs of
//! `ferisc::programs` (their source or their listing, so the page shows real
//! code), with the pins of each state machine, the pads around the chip and
//! what the host queues before enabling. The page loads them like the tests
//! in `crates/ferisc-harness/tests/` do: load, configure, `EXEC` the start-up instructions, queue
//! the TX words, enable.

mod blink_example_builder;
mod counter_example_builder;
mod dmx512_example_builder;
mod ethernet_example_builder;
mod ethernet_frame;
mod ethernet_rx_example_builder;
mod example;
mod example_builder;
mod example_check;
mod example_list;
mod example_machine;
mod example_pad;
mod experiment;
mod four_example_builder;
mod i2c_eeprom_example_builder;
mod i2c_example_builder;
mod nec_example_builder;
mod program_sources;
mod ps2_example_builder;
mod quadrature_example_builder;
mod spi_example_builder;
mod tx_queue;
mod uart_example_builder;
mod uart_rx_example_builder;
mod ws2812_example_builder;

pub use example_list::ExampleList;
