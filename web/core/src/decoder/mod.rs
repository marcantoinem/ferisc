//! Protocol decoders for the waveforms, like a logic analyser's: each turns
//! the levels of a few trace rows into frames. Times are cycles of the
//! 60 MHz clock.

mod clocked_bit_reader;
mod decoder_params;
mod frame;
mod i2c_decoder;
mod line_bit;
mod line_decoder;
mod manchester_bit_reader;
mod one_wire_decoder;
mod protocol_decoder;
mod ps2_decoder;
mod spi_decoder;
mod uart_decoder;
mod ws2812_decoder;

pub use frame::FrameKind;
pub use protocol_decoder::ProtocolDecoder;
