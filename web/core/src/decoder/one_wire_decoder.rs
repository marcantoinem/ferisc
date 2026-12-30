//! 1-Wire.

use super::decoder_params::DecoderParams;
use super::frame::{Frame, FrameKind};
use crate::trace::{CycleSpan, EdgeList, LevelReader, Row};
use crate::words::Number;

const BYTE_BITS: u32 = 8;

/// Decodes the low pulses of a 1-Wire bus, least significant bit first.
pub struct OneWireDecoder {
    row: Row,
    /// A shorter low pulse is a 1.
    slot_cycles: u64,
    /// A low pulse as long is a reset.
    reset_cycles: u64,
    /// The next pulse is the devices' presence.
    follows_reset: bool,
    bit_count: u32,
    first_cycle: u64,
    value: u32,
}

impl OneWireDecoder {
    pub fn new(params: DecoderParams) -> Self {
        OneWireDecoder {
            row: params.row("line"),
            slot_cycles: params.number("slot") as u64,
            reset_cycles: params.number("reset") as u64,
            follows_reset: false,
            bit_count: 0,
            first_cycle: 0,
            value: 0,
        }
    }

    pub fn decode(mut self, levels: &impl LevelReader, span: CycleSpan) -> Vec<Frame> {
        let edges = EdgeList::from_levels(levels, self.row, span.after_first());
        edges
            .pulses(0)
            .filter_map(|pulse| self.read_pulse(pulse))
            .collect()
    }
}

impl OneWireDecoder {
    fn read_pulse(&mut self, pulse: CycleSpan) -> Option<Frame> {
        if pulse.length_cycles() >= self.reset_cycles {
            self.start_byte();
            self.follows_reset = true;
            return Some(Frame::without_value(
                pulse,
                FrameKind::Control,
                "reset".into(),
            ));
        }
        if std::mem::take(&mut self.follows_reset) {
            return Some(Frame::without_value(
                pulse,
                FrameKind::Acknowledged,
                "presence".into(),
            ));
        }
        self.read_bit(pulse)
    }

    fn start_byte(&mut self) {
        self.bit_count = 0;
        self.value = 0;
    }

    fn read_bit(&mut self, pulse: CycleSpan) -> Option<Frame> {
        if self.bit_count == 0 {
            self.first_cycle = pulse.begin_cycle;
        }
        self.value |= u32::from(pulse.length_cycles() < self.slot_cycles) << self.bit_count;
        self.bit_count += 1;
        (self.bit_count == BYTE_BITS).then(|| self.take_frame(pulse.end_cycle))
    }

    fn take_frame(&mut self, end_cycle: u64) -> Frame {
        let value = self.value;
        self.start_byte();
        let span = CycleSpan::new(self.first_cycle, end_cycle);
        let text = Number::from_value(value).to_byte_label();
        Frame::with_value(span, FrameKind::Data, text, value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::RunLevelReader;
    use serde_json::json;

    #[test]
    fn a_byte_follows_the_reset_and_the_presence() {
        let mut runs = vec![(1, 10), (0, 30_000), (1, 100), (0, 5000), (1, 3000)];
        for index in 0..8 {
            runs.extend([(0, 3600 - 3300 * (0xA5 >> index & 1)), (1, 600)]);
        }
        let levels = RunLevelReader::new(&[(0, &runs)]);
        let setup = json!({"line": 0, "slot": 900, "reset": 24_000});
        let decoder = OneWireDecoder::new(DecoderParams::from_value(&setup));
        let frames = decoder.decode(&levels, CycleSpan::new(0, levels.length_cycles()));
        let texts: Vec<_> = frames.iter().map(|frame| frame.text.as_str()).collect();
        assert_eq!(texts, ["reset", "presence", "a5"]);
    }
}
