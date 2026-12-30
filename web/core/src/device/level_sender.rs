//! Levels by hand.

use super::device_params::DeviceParams;
use super::pad_wave::PadWave;
use super::sender::Sender;

/// Sends levels typed as `level cycles, ..`.
pub struct LevelSender {
    gpio: u32,
    /// Arrival Usage: one after the other.
    runs: Vec<(u32, u32)>,
}

impl LevelSender {
    pub fn new(params: DeviceParams) -> Self {
        let words = params.words("runs");
        let pairs = words.as_slice().as_chunks::<2>().0.iter();
        LevelSender {
            gpio: params.number("pin"),
            runs: pairs.map(|pair| (pair[0] & 1, pair[1])).collect(),
        }
    }
}

impl Sender for LevelSender {
    fn send(&self) -> Vec<PadWave> {
        vec![PadWave::from_runs(self.gpio, &self.runs)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_number_with_no_pair_is_left_out() {
        let setup = json!({"pin": 3, "runs": "0 100, 0 50, 1 20, 1"});
        let waves = LevelSender::new(DeviceParams::from_value(&setup)).send();
        assert_eq!(waves, [PadWave::from_runs(3, &[(0, 150), (1, 20)])]);
    }
}
