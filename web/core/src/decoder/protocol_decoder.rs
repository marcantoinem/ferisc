//! The decoder of a setup.

use super::decoder_params::DecoderParams;
use super::frame::Frame;
use super::i2c_decoder::I2cDecoder;
use super::line_decoder::LineDecoder;
use super::one_wire_decoder::OneWireDecoder;
use super::ps2_decoder::Ps2Decoder;
use super::spi_decoder::SpiDecoder;
use super::uart_decoder::UartDecoder;
use super::ws2812_decoder::Ws2812Decoder;
use crate::trace::{CycleSpan, LevelReader};
use serde_json::Value;

/// Decodes levels with the decoder that a setup `{type, params..}` names.
pub struct ProtocolDecoder<'a> {
    setup: &'a Value,
}

impl<'a> ProtocolDecoder<'a> {
    pub fn new(setup: &'a Value) -> Self {
        ProtocolDecoder { setup }
    }

    /// The frames in `span`, in time order; none for an unknown type.
    pub fn decode(&self, levels: &impl LevelReader, span: CycleSpan) -> Vec<Frame> {
        if span.end_cycle < span.begin_cycle + 2 {
            return Vec::new();
        }
        let params = DecoderParams::from_value(self.setup);
        match self.setup["type"].as_str().unwrap_or_default() {
            "uart" => UartDecoder::new(params).decode(levels, span),
            "spi" => SpiDecoder::new(params).decode(levels, span),
            "i2c" => I2cDecoder::new(params).decode(levels, span),
            "onewire" => OneWireDecoder::new(params).decode(levels, span),
            "ws2812" => Ws2812Decoder::new(params).decode(levels, span),
            "ps2" => Ps2Decoder::new(params).decode(levels, span),
            "line" => LineDecoder::new(params).decode(levels, span),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::RunLevelReader;
    use serde_json::json;

    fn frame_count(setup: Value, end_cycle: u64) -> usize {
        // Two characters of a UART, then an idle line.
        let runs = [(1, 4), (0, 18), (1, 4), (0, 18), (1, 4)];
        let levels = RunLevelReader::new(&[(8, &runs)]);
        ProtocolDecoder::new(&setup)
            .decode(&levels, CycleSpan::new(0, end_cycle))
            .len()
    }

    #[test]
    fn the_type_selects_the_decoder() {
        let setup = json!({"type": "uart", "rx": 8, "bit": 2, "bits": 8, "parity": "none"});
        assert_eq!(frame_count(setup, 60), 2);
    }

    #[test]
    fn an_unknown_type_decodes_nothing() {
        assert_eq!(frame_count(json!({"type": "can"}), 60), 0);
    }

    #[test]
    fn a_span_with_no_edge_decodes_nothing() {
        assert_eq!(frame_count(json!({"type": "uart", "rx": 8}), 1), 0);
    }
}
