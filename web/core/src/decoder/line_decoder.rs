use super::clocked_bit_reader::{ClockedBitReader, ClockedLine};
use super::decoder_params::DecoderParams;
use super::frame::{Frame, FrameKind};
use super::line_bit::LineBit;
use super::manchester_bit_reader::ManchesterBitReader;
use crate::coding::{LineCode, WordOrder};
use crate::trace::{CycleSpan, EdgeList, LevelReader, Row};
use crate::words::Number;

/// A line at rest never toggles, which reads as ones.
const NRZI_QUIET_BIT: u32 = 1;

/// Decodes the bits of a line in a generic code as words. A frame starts at
/// the first edge after the line was idle, and each edge sets the bit clock
/// again, so a bit time a little off does not add up.
pub struct LineDecoder {
    row: Row,
    bit_cycles: f64,
    word_bit_count: usize,
    order: WordOrder,
    idle_level: u32,
    code: LineCode,
}

impl LineDecoder {
    pub fn new(params: DecoderParams) -> Self {
        LineDecoder {
            row: params.row("line"),
            bit_cycles: params.bit_cycles(),
            word_bit_count: params.bit_count() as usize,
            order: WordOrder::from_name(&params.choice("order")),
            idle_level: u32::from(params.choice("idle") == "high"),
            code: LineCode::from_name(&params.choice("code")),
        }
    }

    pub fn decode(&self, levels: &impl LevelReader, span: CycleSpan) -> Vec<Frame> {
        let edges = EdgeList::from_levels(levels, self.row, span.after_first());
        let edges = edges.as_slice();
        let clocked = |is_nrzi, quiet_bit| {
            let line = ClockedLine {
                is_nrzi,
                bit_cycles: self.bit_cycles,
                word_bit_count: self.word_bit_count,
                first_level: levels.read_level(self.row, span.begin_cycle),
                quiet_bit,
                end_cycle: span.end_cycle,
            };
            ClockedBitReader::new(edges, line).read()
        };
        let manchester =
            |zero_level| ManchesterBitReader::new(edges, self.bit_cycles, zero_level).read();
        let frames = match self.code {
            LineCode::Nrz => clocked(false, self.idle_level),
            LineCode::Nrzi => clocked(true, NRZI_QUIET_BIT),
            LineCode::Manchester => manchester(0),
            LineCode::ManchesterInverted => manchester(1),
        };
        let words = frames
            .iter()
            .flat_map(|bits| bits.chunks(self.word_bit_count));
        words.map(|word| self.to_frame(word)).collect()
    }
}

impl LineDecoder {
    fn to_frame(&self, word: &[LineBit]) -> Frame {
        let begin_cycle = word[0].span.begin_cycle;
        let span = CycleSpan::new(begin_cycle, word[word.len() - 1].span.end_cycle);
        if word.len() < self.word_bit_count {
            return Frame::without_value(span, FrameKind::Control, leftover_text(word.len()));
        }
        let bit_count = self.word_bit_count as u32;
        let positions = (0..bit_count).map(|position| self.order.bit_index(position, bit_count));
        let value = word
            .iter()
            .zip(positions)
            .fold(0, |value, (bit, i)| value | bit.value << i);
        Frame::with_value(span, FrameKind::Data, self.word_text(value), value)
    }

    fn word_text(&self, value: u32) -> String {
        let digits_count = self.word_bit_count.div_ceil(4);
        match self.word_bit_count {
            8 => Number::from_value(value).to_byte_label(),
            _ => format!("{value:0digits_count$x}"),
        }
    }
}

fn leftover_text(bit_count: usize) -> String {
    match bit_count {
        1 => "+1 bit".to_string(),
        _ => format!("+{bit_count} bits"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::SenderSelector;
    use crate::trace::RunLevelReader;
    use crate::words::Words;
    use serde_json::{Value, json};

    /// What `reader` decodes of what the Bits device of `sender` sends.
    fn decode(sender: &Value, reader: &Value) -> Vec<Frame> {
        let waves = SenderSelector::new(sender)
            .select()
            .expect("a sender")
            .send();
        let runs = waves[0]
            .wave
            .as_slice()
            .iter()
            .map(|run| (run.level, run.length_cycles));
        let levels = RunLevelReader::new(&[(5, &runs.collect::<Vec<_>>())]);
        let span = CycleSpan::new(0, levels.length_cycles() + 400);
        LineDecoder::new(DecoderParams::from_value(reader)).decode(&levels, span)
    }

    fn texts(frames: &[Frame]) -> Vec<&str> {
        frames.iter().map(|frame| frame.text.as_str()).collect()
    }

    #[test]
    fn every_code_reads_what_the_sender_sends() {
        // nrz starts on a bit off the idle level and nrzi on a 0; a word of
        // idle line ends their frame.
        let messages = [
            "0x81 0x55 0xd5 'hi' 0xff 0x80 1",
            "0x7e 0x55 0xd5 'hi' 0 0x80 1",
            "0x55 0x55 0xd5 'hi' 0 0xff 0x80 1",
            "0x55 0x55 0xd5 'hi' 0 0xff 0x80 1",
        ];
        for (code, message) in LineCode::NAMES.into_iter().zip(messages) {
            for order in WordOrder::NAMES {
                for bit_cycles in [6, 7, 16] {
                    let setup = json!({
                        "type": "line", "line": 5, "bit": bit_cycles, "code": code, "bits": 8,
                        "order": order, "idle": "low", "data": message,
                    });
                    let frames = decode(&setup, &setup);
                    let values = frames.iter().filter_map(|frame| frame.value).collect();
                    let sent = Words::from_text(message);
                    assert_eq!(
                        Words::from_values(values),
                        sent,
                        "{code}, {order}, {bit_cycles}"
                    );
                }
            }
        }
    }

    /// 0xabc and 0x123 in 12 bits, most significant first, sent a little slow
    /// for a reader of 20 cycles a bit: each edge sets the clock again.
    fn read_slow_sender(code: &str, bit_count: u32) -> Vec<Frame> {
        let sender = json!({
            "type": "line", "bit": 21, "code": "manchester", "bits": 12, "order": "msb first",
            "data": "0xabc 0x123",
        });
        let reader = json!({
            "line": 5, "bit": 20, "code": code, "bits": bit_count, "order": "msb first",
        });
        decode(&sender, &reader)
    }

    #[test]
    fn the_word_size_is_the_reader_s() {
        assert_eq!(texts(&read_slow_sender("manchester", 12)), ["abc", "123"]);
        assert_eq!(
            texts(&read_slow_sender("manchester", 8)),
            ["ab", "c1", "23 '#'"]
        );
    }

    #[test]
    fn the_bits_left_over_are_counted() {
        assert_eq!(
            texts(&read_slow_sender("manchester", 16)),
            ["abc1", "+8 bits"]
        );
        assert_eq!(texts(&read_slow_sender("manchester", 23))[1], "+1 bit");
    }

    #[test]
    fn the_other_polarity_reads_every_bit_inverted() {
        assert_eq!(
            texts(&read_slow_sender("manchester inverted", 12)),
            ["543", "edc"]
        );
    }
}
