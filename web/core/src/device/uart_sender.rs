//! A UART's transmitter.

use super::device_params::DeviceParams;
use super::pad_wave::PadWave;
use super::sender::Sender;
use crate::coding::Parity;

/// Sends bytes in 8 bits, least significant first.
pub struct UartSender {
    gpio: u32,
    bit_cycles: u32,
    parity: Parity,
    /// Arrival Usage: one after the other.
    bytes: Vec<u32>,
}

impl UartSender {
    pub fn new(params: DeviceParams) -> Self {
        UartSender {
            gpio: params.number("pin"),
            bit_cycles: params.number("bit").max(1),
            parity: Parity::from_name(&params.choice("parity")),
            bytes: params.bytes("data"),
        }
    }
}

impl Sender for UartSender {
    /// Two bit times high before the message and after each byte: its stop
    /// bit and a bit of idle.
    fn send(&self) -> Vec<PadWave> {
        let bit = self.bit_cycles;
        let mut runs = vec![(1, 2 * bit)];
        for &byte in &self.bytes {
            runs.push((0, bit));
            runs.extend((0..8).map(|index| (byte >> index & 1, bit)));
            runs.extend(self.parity.bit_of(byte).map(|parity| (parity, bit)));
            runs.push((1, 2 * bit));
        }
        vec![PadWave::from_runs(self.gpio, &runs)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn wave(bit_cycles: u32, parity: &str, data: &str) -> String {
        let setup = json!({"pin": 8, "bit": bit_cycles, "parity": parity, "data": data});
        UartSender::new(DeviceParams::from_value(&setup)).send()[0]
            .wave
            .to_source()
    }

    #[test]
    fn a_byte_goes_least_significant_bit_first() {
        // Idle, start, 1 0 0 0 0 0 1 0, stop.
        assert_eq!(
            wave(10, "none", "'A'"),
            "1 20, 0 10, 1 10, 0 50, 1 10, 0 10, 1 20"
        );
    }

    #[test]
    fn a_parity_bit_follows_the_byte() {
        // 3 has six zeros, then an even parity of 0.
        assert_eq!(wave(1, "even", "3"), "1 2, 0 1, 1 2, 0 7, 1 2");
    }
}
