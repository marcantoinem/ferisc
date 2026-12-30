//! One packet on the pair.

use super::usb_pair::{J, K, SE0};
use crate::line::{BitOrder, LineCode};

/// A packet from its PID on, without SYNC and the end of packet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsbPacket {
    pub bytes: Vec<u8>,
}

impl UsbPacket {
    /// First byte of every packet.
    const SYNC: u8 = 0x80;

    /// Reads a packet from the pair at each clock, `bit_clocks` clocks per
    /// bit.
    ///
    /// # Assumptions
    ///
    /// `samples` hold one whole packet that follows the specification: J, a
    /// SYNC, whole bytes with their stuff bits, two bits of SE0, then J for
    /// at least one bit.
    ///
    /// # Panics
    ///
    /// When the packet does not follow the specification, with the rule it
    /// breaks.
    pub fn from_samples(samples: &[u8], bit_clocks: usize) -> Self {
        let start = samples.iter().position(|&p| p == K).expect("a packet");
        let idle = samples[..start].iter().all(|&p| p == J);
        assert!(idle, "J before the packet");
        let middles = samples[start..].iter().skip(bit_clocks / 2);
        let levels: Vec<bool> = middles
            .step_by(bit_clocks)
            .take_while(|&&p| p != SE0)
            .map(|&p| Self::level(p))
            .collect();
        Self::check_end(&samples[start..], levels.len(), bit_clocks);
        Self::from_levels(&levels)
    }

    /// The packet as line levels, J high, SYNC included.
    pub fn to_levels(&self) -> Vec<bool> {
        let bytes = [&[Self::SYNC], self.bytes.as_slice()].concat();
        LineCode::USB.encode(&BitOrder::LsbFirst.to_bits(&bytes), true)
    }
}

impl UsbPacket {
    fn level(pair: u8) -> bool {
        assert!(pair == J || pair == K, "J or K inside the packet");
        pair == J
    }

    /// Checks what follows the last of `level_count` levels.
    fn check_end(packet: &[u8], level_count: usize, bit_clocks: usize) {
        let first_se0 = level_count * bit_clocks + bit_clocks / 2;
        let body = packet[..first_se0].iter().rposition(|&p| p != SE0);
        let end = &packet[body.expect("levels before SE0") + 1..];
        let se0_clocks = end.iter().take_while(|&&p| p == SE0).count();
        assert_eq!(
            se0_clocks,
            2 * bit_clocks,
            "clocks of SE0 at the end of packet"
        );
        let j_clocks = end[se0_clocks..].iter().take_while(|&&p| p == J).count();
        assert!(
            j_clocks >= bit_clocks,
            "J for a bit after the end of packet: {j_clocks} clocks"
        );
    }

    fn from_levels(levels: &[bool]) -> Self {
        let decoded = LineCode::USB.decode(levels, levels.len(), true);
        let (bits, used) = decoded.expect("bit stuffing");
        assert_eq!(used, levels.len(), "levels after the last bit");
        let (bytes, rest) = bits.as_chunks::<8>();
        assert!(rest.is_empty(), "whole bytes");
        let mut bytes = bytes.iter().map(Self::byte);
        assert_eq!(bytes.next(), Some(Self::SYNC), "SYNC");
        UsbPacket {
            bytes: bytes.collect(),
        }
    }

    fn byte(bits: &[bool; 8]) -> u8 {
        bits.iter()
            .rev()
            .fold(0, |byte, &bit| byte << 1 | u8::from(bit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIT_CLOCKS: usize = 4;

    /// A packet with stuff bits, on the pair, `se0_bits` bits of SE0 long.
    fn samples(se0_bits: usize) -> (UsbPacket, Vec<u8>) {
        let packet = UsbPacket {
            bytes: vec![0xC3, 0xFF, 0x7F],
        };
        let levels = packet.to_levels().into_iter();
        let pairs = levels.map(|level| if level { J } else { K });
        let end = std::iter::repeat_n(SE0, se0_bits).chain([J, J]);
        let bits = [J].into_iter().chain(pairs).chain(end);
        let samples = bits.flat_map(|pair| [pair; BIT_CLOCKS]).collect();
        (packet, samples)
    }

    #[test]
    fn a_packet_reads_back() {
        let (packet, samples) = samples(2);
        assert_eq!(UsbPacket::from_samples(&samples, BIT_CLOCKS), packet);
    }

    #[test]
    #[should_panic(expected = "clocks of SE0")]
    fn a_long_end_of_packet_is_refused() {
        UsbPacket::from_samples(&samples(3).1, BIT_CLOCKS);
    }
}
