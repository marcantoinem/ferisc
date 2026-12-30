//! SPI.

use super::decoder_params::DecoderParams;
use super::frame::{Frame, FrameKind};
use crate::trace::{CycleSpan, LevelReader, Row};

/// Decodes the words of an SPI bus, most significant bit first; a word
/// starts and ends with CS.
pub struct SpiDecoder {
    sck: Row,
    mosi: Row,
    miso: Row,
    /// Active low.
    cs: Row,
    /// The level of SCK after the edge that samples.
    sampling_level: u32,
    bit_count: u32,
    word: PartialWord,
}

/// A word whose last bits are still to come.
#[derive(Clone, Copy, Debug, Default)]
struct PartialWord {
    bit_count: u32,
    first_cycle: u64,
    mosi: u32,
    miso: u32,
}

impl SpiDecoder {
    pub fn new(params: DecoderParams) -> Self {
        let mode = params.number("mode");
        SpiDecoder {
            sck: params.row("sck"),
            mosi: params.row("mosi"),
            miso: params.row("miso"),
            cs: params.row("cs"),
            sampling_level: u32::from((mode >> 1 ^ mode & 1) == 0),
            bit_count: params.bit_count(),
            word: PartialWord::default(),
        }
    }

    pub fn decode(mut self, levels: &impl LevelReader, span: CycleSpan) -> Vec<Frame> {
        let cycles = span.after_first().cycles();
        cycles
            .filter_map(|cycle| self.read_cycle(levels, cycle))
            .collect()
    }
}

impl SpiDecoder {
    /// The word that ends at `cycle`, if any.
    fn read_cycle(&mut self, levels: &impl LevelReader, cycle: u64) -> Option<Frame> {
        if self.cs.is_present() && levels.read_level(self.cs, cycle) == 1 {
            self.word = PartialWord::default();
            return None;
        }
        let sck = levels.read_level(self.sck, cycle);
        if sck != self.sampling_level || levels.read_level(self.sck, cycle - 1) == sck {
            return None;
        }
        self.word = PartialWord {
            bit_count: self.word.bit_count + 1,
            first_cycle: self.word.first_cycle_or(cycle),
            mosi: self.word.mosi << 1 | levels.read_level(self.mosi, cycle),
            miso: self.word.miso << 1 | levels.read_level(self.miso, cycle),
        };
        (self.word.bit_count == self.bit_count).then(|| self.take_frame(cycle))
    }

    fn take_frame(&mut self, last_cycle: u64) -> Frame {
        let word = std::mem::take(&mut self.word);
        let digits_count = self.bit_count.div_ceil(4) as usize;
        let mosi = format!("{:0digits_count$x}", word.mosi);
        let text = match self.miso.is_present() {
            true => format!("{mosi} / {:0digits_count$x}", word.miso),
            false => mosi,
        };
        let span = CycleSpan::new(word.first_cycle, last_cycle + 1);
        Frame::with_value(span, FrameKind::Data, text, word.mosi)
    }
}

impl PartialWord {
    fn first_cycle_or(&self, cycle: u64) -> u64 {
        match self.bit_count {
            0 => cycle,
            _ => self.first_cycle,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::RunLevelReader;
    use serde_json::json;

    /// 0xA5 on MOSI, 4 cycles a bit, SCK high in the second half of each; CS
    /// is high for `deselected_cycles` first, and goes low for the rest.
    fn texts(miso: i64, deselected_cycles: u64) -> Vec<String> {
        let bits = (0..8).rev().map(|index| 0xA5 >> index & 1);
        let mosi: Vec<(u32, u64)> = [(0, 4)]
            .into_iter()
            .chain(bits.map(|bit| (bit, 4)))
            .collect();
        let clock = std::iter::repeat_n([(0, 2), (1, 2)], 8).flatten();
        let sck: Vec<(u32, u64)> = [(0, 4)].into_iter().chain(clock).chain([(0, 4)]).collect();
        let cs = [(1, deselected_cycles), (0, 40)];
        let levels = RunLevelReader::new(&[(8, &sck), (9, &mosi), (10, &cs)]);
        let setup = json!({"sck": 8, "mosi": 9, "miso": miso, "cs": 10, "mode": "0", "bits": 8});
        let decoder = SpiDecoder::new(DecoderParams::from_value(&setup));
        let frames = decoder.decode(&levels, CycleSpan::new(0, 40));
        frames.into_iter().map(|frame| frame.text).collect()
    }

    #[test]
    fn a_word_is_read_while_cs_is_low() {
        assert_eq!(texts(-1, 2), ["a5"]);
    }

    #[test]
    fn miso_follows_mosi_when_there_is_one() {
        assert_eq!(texts(9, 2), ["a5 / a5"]);
    }

    #[test]
    fn a_word_does_not_start_before_cs() {
        assert_eq!(texts(-1, 10), [""; 0]);
    }
}
