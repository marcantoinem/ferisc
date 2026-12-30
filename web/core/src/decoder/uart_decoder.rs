//! UART.

use super::decoder_params::DecoderParams;
use super::frame::{Frame, FrameKind};
use crate::coding::Parity;
use crate::trace::{CycleSpan, LevelReader, Row};
use crate::words::Number;

/// Decodes the characters of a UART line, least significant bit first.
pub struct UartDecoder {
    row: Row,
    /// 1 for a line that is idle low.
    inverted: u32,
    bit_cycles: f64,
    bit_count: u32,
    parity: Parity,
}

impl UartDecoder {
    pub fn new(params: DecoderParams) -> Self {
        UartDecoder {
            row: params.row("rx"),
            inverted: u32::from(params.choice("invert") == "low"),
            bit_cycles: params.bit_cycles(),
            bit_count: params.bit_count(),
            parity: Parity::from_name(&params.choice("parity")),
        }
    }

    /// The characters whose stop bit is in the span.
    pub fn decode(&self, levels: &impl LevelReader, span: CycleSpan) -> Vec<Frame> {
        let mut frames = Vec::new();
        let mut rest = span.after_first().cycles();
        while let Some(start) = rest.find(|&cycle| self.starts_at(levels, cycle)) {
            let stop = self.bit_middle(start, self.stop_position());
            if stop >= span.end_cycle as f64 {
                break;
            }
            frames.push(self.read_frame(levels, start));
            rest.start = stop as u64 + 1;
        }
        frames
    }
}

impl UartDecoder {
    /// A falling edge that is still low in the middle of the start bit.
    fn starts_at(&self, levels: &impl LevelReader, cycle: u64) -> bool {
        self.level(levels, cycle as f64 - 1.0) == 1
            && self.level(levels, cycle as f64) == 0
            && self.level(levels, self.bit_middle(cycle, 0)) == 0
    }

    fn level(&self, levels: &impl LevelReader, cycle: f64) -> u32 {
        levels.read_level(self.row, cycle as u64) ^ self.inverted
    }

    /// The middle of the bit at `position`, the start bit being 0.
    fn bit_middle(&self, start: u64, position: u32) -> f64 {
        start as f64 + self.bit_cycles * (f64::from(position) + 0.5)
    }

    fn stop_position(&self) -> u32 {
        1 + self.bit_count + u32::from(self.parity != Parity::None)
    }

    fn read_frame(&self, levels: &impl LevelReader, start: u64) -> Frame {
        let bit = |position| self.level(levels, self.bit_middle(start, position));
        let value = (0..self.bit_count).fold(0, |value, index| value | bit(index + 1) << index);
        let sent = self.parity.bit_of(value).map(|_| bit(self.bit_count + 1));
        let parity_error = (sent != self.parity.bit_of(value)).then_some(" parity!");
        let stop_error = (bit(self.stop_position()) != 1).then_some(" no stop");
        let errors: String = [parity_error, stop_error].into_iter().flatten().collect();
        let kind = match errors.is_empty() {
            true => FrameKind::Data,
            false => FrameKind::Error,
        };
        let length_cycles = self.bit_cycles * f64::from(self.stop_position() + 1);
        let span = CycleSpan::new(start, (start as f64 + length_cycles) as u64);
        let text = Number::from_value(value).to_byte_label() + &errors;
        Frame::with_value(span, kind, text, value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::RunLevelReader;
    use serde_json::{Value, json};

    /// `H` in bits of 16 cycles, with an even parity bit, then a stop bit at
    /// `stop`.
    fn decode(setup: Value, stop: u32) -> Vec<Frame> {
        let mut runs = vec![(1, 32), (0, 16)];
        runs.extend((0..8).map(|index| (u32::from(b'H') >> index & 1, 16)));
        runs.extend([(0, 16), (stop, 16), (1, 32)]);
        let levels = RunLevelReader::new(&[(8, &runs)]);
        let span = CycleSpan::new(0, levels.length_cycles());
        UartDecoder::new(DecoderParams::from_value(&setup)).decode(&levels, span)
    }

    fn setup(parity: &str) -> Value {
        json!({"rx": 8, "bit": 16, "bits": 8, "parity": parity, "invert": "high"})
    }

    #[test]
    fn a_character_is_read_with_its_parity() {
        let frames = decode(setup("even"), 1);
        assert_eq!(frames.len(), 1);
        assert_eq!(
            (frames[0].text.as_str(), frames[0].kind),
            ("48 'H'", FrameKind::Data)
        );
        assert_eq!(
            (frames[0].start_cycle, frames[0].end_cycle),
            (32, 32 + 11 * 16)
        );
    }

    #[test]
    fn a_wrong_parity_is_an_error() {
        let frames = decode(setup("odd"), 1);
        assert_eq!(
            (frames[0].text.as_str(), frames[0].kind),
            ("48 'H' parity!", FrameKind::Error)
        );
    }

    #[test]
    fn a_missing_stop_bit_is_an_error() {
        assert_eq!(decode(setup("even"), 0)[0].text, "48 'H' no stop");
    }

    #[test]
    fn a_character_cut_by_the_end_is_not_read() {
        let levels = RunLevelReader::new(&[(8, &[(1, 32), (0, 100)])]);
        let setup = setup("none");
        let decoder = UartDecoder::new(DecoderParams::from_value(&setup));
        assert_eq!(decoder.decode(&levels, CycleSpan::new(0, 130)), []);
    }

    #[test]
    fn a_glitch_is_no_start_bit() {
        let levels = RunLevelReader::new(&[(8, &[(1, 32), (0, 4), (1, 1)])]);
        let setup = setup("none");
        let decoder = UartDecoder::new(DecoderParams::from_value(&setup));
        assert_eq!(decoder.decode(&levels, CycleSpan::new(0, 400)), []);
    }
}
