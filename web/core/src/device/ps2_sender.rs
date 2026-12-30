//! A PS/2 keyboard.

use super::device_params::DeviceParams;
use super::pad_wave::PadWave;
use super::sender::Sender;

/// Half clock periods between two frames.
const GAP_HALF_COUNT: u32 = 20;

/// Sends bytes in frames of 11 bits: start 0, the byte from its least
/// significant bit, odd parity, stop 1. DATA changes in the middle of the
/// high half of CLK, and the host reads it when CLK falls.
pub struct Ps2Sender {
    data_gpio: u32,
    clock_gpio: u32,
    half_cycles: u32,
    /// Arrival Usage: one after the other.
    bytes: Vec<u32>,
}

impl Ps2Sender {
    pub fn new(params: DeviceParams) -> Self {
        Ps2Sender {
            data_gpio: params.number("data"),
            clock_gpio: params.number("clock"),
            half_cycles: params.number("half").max(2),
            bytes: params.bytes("bytes"),
        }
    }
}

impl Sender for Ps2Sender {
    fn send(&self) -> Vec<PadWave> {
        let half = self.half_cycles;
        let (before, after) = (half >> 1, half - (half >> 1));
        let mut data = vec![(1, 4 * half)];
        let mut clock = data.clone();
        for &byte in &self.bytes {
            for bit in frame_bits(byte) {
                data.push((bit, 2 * half));
                clock.extend([(1, before), (0, half), (1, after)]);
            }
            data.push((1, GAP_HALF_COUNT * half));
            clock.push((1, GAP_HALF_COUNT * half));
        }
        vec![
            PadWave::from_runs(self.data_gpio, &data),
            PadWave::from_runs(self.clock_gpio, &clock),
        ]
    }
}

fn frame_bits(byte: u32) -> impl Iterator<Item = u32> {
    let parity = 1 - (byte.count_ones() & 1);
    std::iter::once(0)
        .chain((0..8).map(move |index| byte >> index & 1))
        .chain([parity, 1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_clock_falls_once_a_bit() {
        let setup = json!({"data": 8, "clock": 9, "half": 100, "bytes": "0x1c"});
        let waves = Ps2Sender::new(DeviceParams::from_value(&setup)).send();
        assert_eq!(waves[0].wave.length_cycles(), waves[1].wave.length_cycles());
        let low_count = waves[1]
            .wave
            .as_slice()
            .iter()
            .filter(|run| run.level == 0)
            .count();
        assert_eq!(low_count, 11);
    }
}
