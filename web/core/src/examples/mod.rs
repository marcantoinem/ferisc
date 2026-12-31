//! Example setups for the simulator, built from `ferisc::programs`. Each shows
//! the program's real source or listing, and holds the pins of the state
//! machines, the pads around the chip and what the host queues before enabling.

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
