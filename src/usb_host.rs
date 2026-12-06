//! Model of a USB low-speed host on a pair of bidirectional GPIOs, for
//! the whole-chip tests of a device on the chip: it drives packets onto the
//! pair, lets the device drive it when its outputs are on, and decodes the
//! packets the device sends.

use crate::Chip;
use crate::coder::{LineCode, lsb_first};
use std::collections::VecDeque;

/// J (idle): D- high, D+ low on a low-speed pair. Bit 0 is D-, bit 1 D+.
pub const J: u8 = 0b01;
pub const K: u8 = 0b10;
pub const SE0: u8 = 0b00;

pub struct UsbHost {
    /// Clocks per bit.
    pub bit: usize,
    /// GPIO of D-; D+ is the next one. Must be 0 to 6 (`uio`).
    pub pin: u8,
    /// Levels the host drives, one per clock.
    drive: VecDeque<u8>,
    /// The pair at each clock while the device drives it, one entry per
    /// packet (from the clock the device takes the pair).
    pub sent: Vec<Vec<u8>>,
    driving: bool,
    /// Both sides drove the pair at once.
    pub collisions: usize,
}

impl UsbHost {
    pub fn new(bit: usize, pin: u8) -> UsbHost {
        UsbHost {
            bit,
            pin,
            drive: VecDeque::new(),
            sent: Vec::new(),
            driving: false,
            collisions: 0,
        }
    }

    /// Queues a packet, given from its PID on: SYNC, the packet with NRZI
    /// and bit stuffing, two bits of SE0 and one of J.
    pub fn send(&mut self, packet: &[u8]) {
        let bits = [lsb_first(&[0x80]), lsb_first(packet)].concat();
        for level in LineCode::USB.encode(&bits, true) {
            let pair = if level { J } else { K };
            self.drive.extend(std::iter::repeat_n(pair, self.bit));
        }
        self.drive.extend(std::iter::repeat_n(SE0, 2 * self.bit));
        self.drive.extend(std::iter::repeat_n(J, self.bit));
    }

    /// The host is done sending.
    pub fn idle(&self) -> bool {
        self.drive.is_empty()
    }

    /// One clock: resolves the pair and drives the chip's inputs.
    pub fn clock(&mut self, chip: &mut Chip<'_>) {
        let mask = 0b11 << self.pin;
        let oe = (chip.uio_oe & mask) >> self.pin;
        assert!(
            oe == 0 || oe == 0b11,
            "the device drives one line of the pair"
        );
        let host = self.drive.pop_front();
        let pair = if oe == 0b11 {
            if host.is_some() {
                self.collisions += 1;
            }
            if !self.driving {
                self.sent.push(Vec::new());
            }
            let pair = (chip.uio_out & mask) >> self.pin;
            self.sent.last_mut().unwrap().push(pair);
            pair
        } else {
            host.unwrap_or(J) // the device's pull-up on D- keeps the idle pair at J
        };
        self.driving = oe == 0b11;
        chip.uio_in = (chip.uio_in & !mask) | pair << self.pin;
    }

    /// Bytes of a packet the device sent, from its PID on: checks SYNC, the
    /// bit stuffing and the end of packet (two bits of SE0, then J).
    pub fn decode(&self, samples: &[u8]) -> Vec<u8> {
        let start = samples.iter().position(|&p| p == K).expect("a packet");
        assert!(
            samples[..start].iter().all(|&p| p == J),
            "J before the packet"
        );
        let mut levels = Vec::new();
        let mut at = start + self.bit / 2;
        while samples[at] != SE0 {
            assert!(
                samples[at] == J || samples[at] == K,
                "J or K inside the packet"
            );
            levels.push(samples[at] == J);
            at += self.bit;
        }
        let se0_from = samples[..at].iter().rposition(|&p| p != SE0).unwrap() + 1;
        let se0 = samples[se0_from..]
            .iter()
            .take_while(|&&p| p == SE0)
            .count();
        assert!(se0 == 2 * self.bit, "end of packet: {se0} clocks of SE0");
        let j = samples[se0_from + se0..]
            .iter()
            .take_while(|&&p| p == J)
            .count();
        assert!(
            j >= self.bit,
            "J for a bit after the end of packet: {j} clocks"
        );
        let (bits, used) = LineCode::USB
            .decode(&levels, levels.len(), true)
            .expect("bit stuffing");
        assert_eq!(used, levels.len());
        assert_eq!(bits[..8], lsb_first(&[0x80])[..], "SYNC");
        assert_eq!(bits.len() % 8, 0, "whole bytes");
        bits[8..]
            .chunks(8)
            .map(|b| b.iter().rev().fold(0u8, |a, &x| a << 1 | u8::from(x)))
            .collect()
    }
}
