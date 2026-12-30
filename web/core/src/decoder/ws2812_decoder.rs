//! WS2812.

use super::decoder_params::DecoderParams;
use super::frame::{Frame, FrameKind};
use crate::trace::{CycleSpan, EdgeList, LevelReader, Row};

/// Green, red and blue, 8 bits each.
const COLOR_BITS: u32 = 24;

/// Decodes the colours on a WS2812 data line, most significant bit first.
pub struct Ws2812Decoder {
    row: Row,
    /// A longer high pulse is a 1.
    one_cycles: u64,
    /// A longer low is a reset.
    reset_cycles: u64,
    last_fall: Option<u64>,
    bit_count: u32,
    first_cycle: u64,
    value: u32,
}

impl Ws2812Decoder {
    pub fn new(params: DecoderParams) -> Self {
        Ws2812Decoder {
            row: params.row("line"),
            one_cycles: params.number("one") as u64,
            reset_cycles: params.number("reset") as u64,
            last_fall: None,
            bit_count: 0,
            first_cycle: 0,
            value: 0,
        }
    }

    pub fn decode(mut self, levels: &impl LevelReader, span: CycleSpan) -> Vec<Frame> {
        let edges = EdgeList::from_levels(levels, self.row, span.after_first());
        edges
            .pulses(1)
            .filter_map(|pulse| self.read_pulse(pulse))
            .collect()
    }
}

impl Ws2812Decoder {
    fn read_pulse(&mut self, pulse: CycleSpan) -> Option<Frame> {
        let last_fall = self.last_fall.replace(pulse.end_cycle);
        if last_fall.is_some_and(|fall| pulse.begin_cycle - fall > self.reset_cycles) {
            self.bit_count = 0;
        }
        self.read_bit(pulse);
        (self.bit_count == COLOR_BITS).then(|| self.take_frame(pulse.end_cycle))
    }

    fn read_bit(&mut self, pulse: CycleSpan) {
        if self.bit_count == 0 {
            (self.first_cycle, self.value) = (pulse.begin_cycle, 0);
        }
        self.value = self.value << 1 | u32::from(pulse.length_cycles() > self.one_cycles);
        self.bit_count += 1;
    }

    fn take_frame(&mut self, end_cycle: u64) -> Frame {
        self.bit_count = 0;
        let [_, green, red, blue] = self.value.to_be_bytes();
        let span = CycleSpan::new(self.first_cycle, end_cycle);
        let text = format!("#{red:02x}{green:02x}{blue:02x}");
        let color = Some(format!("rgb({red},{green},{blue})"));
        Frame {
            color,
            ..Frame::with_value(span, FrameKind::Data, text, self.value)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::RunLevelReader;
    use serde_json::json;

    /// The runs of `bit_count` bits of green 0x10, red 0x20, blue 0x30.
    fn bits(bit_count: u32) -> impl Iterator<Item = (u32, u64)> {
        let bit = |index: u32| 0x10_20_30_u64 >> index & 1;
        (24 - bit_count..24)
            .rev()
            .flat_map(move |i| [(1, 24 + 24 * bit(i)), (0, 51 - 24 * bit(i))])
    }

    fn decode(runs: &[(u32, u64)]) -> Vec<Frame> {
        let levels = RunLevelReader::new(&[(8, runs)]);
        let setup = json!({"line": 8, "one": 36, "reset": 600});
        let decoder = Ws2812Decoder::new(DecoderParams::from_value(&setup));
        decoder.decode(&levels, CycleSpan::new(0, levels.length_cycles()))
    }

    #[test]
    fn a_colour_is_red_green_and_blue() {
        let runs: Vec<_> = [(0, 1000)]
            .into_iter()
            .chain(bits(24))
            .chain([(1, 1)])
            .collect();
        let frames = decode(&runs);
        assert_eq!(frames[0].text, "#201030");
        assert_eq!(frames[0].color.as_deref(), Some("rgb(32,16,48)"));
    }

    #[test]
    fn a_reset_drops_the_bits_before_it() {
        let cut = [(0, 1000)].into_iter().chain(bits(5)).chain([(0, 700)]);
        let runs: Vec<_> = cut.chain(bits(24)).chain([(1, 1)]).collect();
        let frames = decode(&runs);
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].text, "#201030");
    }
}
