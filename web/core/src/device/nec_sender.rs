//! A NEC remote control.

use super::device_params::DeviceParams;
use super::pad_wave::PadWave;
use super::sender::Sender;

/// Sends a NEC frame as a demodulating receiver gives it: low during a
/// burst. The frame is the address, its inverse, the command, its inverse,
/// from bit 0; then come the repeat codes of a button held down.
pub struct NecSender {
    gpio: u32,
    address: u32,
    command: u32,
    repeat_count: u32,
    /// Cycles of the protocol's unit, 562.5 µs.
    unit_cycles: u32,
}

impl NecSender {
    pub fn new(params: DeviceParams) -> Self {
        NecSender {
            gpio: params.number("pin"),
            address: params.number("address") & 0xFF,
            command: params.number("command") & 0xFF,
            repeat_count: params.number("repeats"),
            unit_cycles: params.number("unit").max(1),
        }
    }
}

impl Sender for NecSender {
    fn send(&self) -> Vec<PadWave> {
        let unit = self.unit_cycles;
        let mut runs = vec![(1, unit), (0, 16 * unit), (1, 8 * unit)];
        for index in 0..32 {
            // A 1 is a gap of three units.
            let gap_count = 1 + 2 * (self.frame() >> index & 1);
            runs.extend([(0, unit), (1, gap_count * unit)]);
        }
        runs.extend([(0, unit), (1, 72 * unit)]);
        for _ in 0..self.repeat_count {
            runs.extend([(0, 16 * unit), (1, 4 * unit), (0, unit), (1, 171 * unit)]);
        }
        vec![PadWave::from_runs(self.gpio, &runs)]
    }
}

impl NecSender {
    fn frame(&self) -> u32 {
        let with_inverse = |byte: u32| byte | (!byte & 0xFF) << 8;
        with_inverse(self.address) | with_inverse(self.command) << 16
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_frame_and_a_repeat_code_have_the_length_of_the_protocol() {
        let setup = json!({"pin": 8, "address": 4, "command": 8, "repeats": 1, "unit": 1});
        let waves = NecSender::new(DeviceParams::from_value(&setup)).send();
        // Header, 32 bits of which 16 are 1, end; then the repeat code.
        let frame_cycles = 25 + 32 + 16 + 16 * 3 + 73;
        assert_eq!(waves[0].wave.length_cycles(), frame_cycles + 192);
    }
}
