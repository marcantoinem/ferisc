//! Any line, from words.

use super::device_params::DeviceParams;
use super::pad_wave::PadWave;
use super::sender::Sender;
use crate::coding::{LineCode, WordOrder};
use crate::words::Words;

/// Sends words as bits in a generic code, with two bit times of idle line
/// around them.
pub struct LineSender {
    gpio: u32,
    bit_cycles: u32,
    word_bit_count: u32,
    order: WordOrder,
    idle_level: u32,
    code: LineCode,
    words: Words,
}

impl LineSender {
    pub fn new(params: DeviceParams) -> Self {
        LineSender {
            gpio: params.number("pin"),
            bit_cycles: params.number("bit").max(2),
            word_bit_count: params.number("bits").clamp(1, 32),
            order: WordOrder::from_name(&params.choice("order")),
            idle_level: u32::from(params.choice("idle") == "high"),
            code: LineCode::from_name(&params.choice("code")),
            words: params.words("data"),
        }
    }
}

impl Sender for LineSender {
    fn send(&self) -> Vec<PadWave> {
        let idle = (self.idle_level, 2 * self.bit_cycles);
        let mut runs = vec![idle];
        for bit in self.bits() {
            // NRZI toggles from the level before the bit.
            let level = runs[runs.len() - 1].0;
            runs.extend(self.runs_of(bit, level));
        }
        runs.push(idle);
        vec![PadWave::from_runs(self.gpio, &runs)]
    }
}

impl LineSender {
    fn bits(&self) -> impl Iterator<Item = u32> + '_ {
        let count = self.word_bit_count;
        let bits_of = move |&word: &u32| {
            (0..count).map(move |position| word >> self.order.bit_index(position, count) & 1)
        };
        self.words.as_slice().iter().flat_map(bits_of)
    }

    /// The two halves of a bit that follows `level`.
    fn runs_of(&self, bit: u32, level: u32) -> [(u32, u32); 2] {
        let (first, second) = match self.code {
            LineCode::Nrz => (bit, bit),
            LineCode::Nrzi => (level ^ (1 - bit), level ^ (1 - bit)),
            LineCode::Manchester => (1 - bit, bit),
            LineCode::ManchesterInverted => (bit, 1 - bit),
        };
        let half_cycles = self.bit_cycles / 2;
        [
            (first, half_cycles),
            (second, self.bit_cycles - half_cycles),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn each_code_has_its_levels() {
        let cases = [
            ("nrz", "0 20, 1 10, 0 10, 1 10, 0 20"),
            ("nrzi", "0 30, 1 20, 0 20"),
            ("manchester", "0 25, 1 10, 0 10, 1 5, 0 20"),
            ("manchester inverted", "0 20, 1 5, 0 10, 1 10, 0 25"),
        ];
        for (code, wave) in cases {
            let setup = json!({"bit": 10, "bits": 3, "code": code, "data": "0b101"});
            let waves = LineSender::new(DeviceParams::from_value(&setup)).send();
            assert_eq!(waves[0].wave.to_source(), wave, "{code}");
        }
    }
}
