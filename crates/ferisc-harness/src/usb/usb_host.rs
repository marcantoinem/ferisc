//! The host side of the pair.

use super::UsbPacket;
use super::usb_pair::{J, K, SE0};
use crate::Chip;
use std::collections::VecDeque;

/// A USB low-speed host on a pair of bidirectional GPIOs, for the tests of a
/// device on the chip: it drives packets onto the pair, lets the device
/// drive it when its outputs are on, and records what the device sends.
///
/// # Assumptions
///
/// D- is on GPIO 0 to 6 and D+ on the next one.
pub struct UsbHost {
    bit_clocks: usize,
    d_minus: u8,
    /// Levels left to drive, one per clock. Arrival Usage.
    drive: VecDeque<u8>,
    /// The pair at each clock while the device drives it, one entry per
    /// packet. Arrival Usage.
    sent: Vec<Vec<u8>>,
    device_drives: bool,
    collision_count: usize,
}

impl UsbHost {
    /// A host at `bit_clocks` clocks per bit, D- on GPIO `d_minus`.
    pub fn new(bit_clocks: usize, d_minus: u8) -> Self {
        UsbHost {
            bit_clocks,
            d_minus,
            drive: VecDeque::new(),
            sent: Vec::new(),
            device_drives: false,
            collision_count: 0,
        }
    }

    /// Queues a packet, given from its PID on: SYNC, the packet with NRZI
    /// and bit stuffing, two bits of SE0 and one of J.
    pub fn send(&mut self, packet: &[u8]) {
        let packet = UsbPacket {
            bytes: packet.to_vec(),
        };
        let pairs = packet.to_levels().into_iter().map(|level| match level {
            true => J,
            false => K,
        });
        let bits = pairs.chain([SE0, SE0, J]);
        let clocks = bits.flat_map(|pair| std::iter::repeat_n(pair, self.bit_clocks));
        self.drive.extend(clocks);
    }

    /// The host is done sending.
    pub fn is_idle(&self) -> bool {
        self.drive.is_empty()
    }

    /// Packets the device has sent, or is sending.
    pub fn sent_count(&self) -> usize {
        self.sent.len()
    }

    /// Reads packet `index` of the device.
    ///
    /// # Panics
    ///
    /// When there is no such packet, or as [`UsbPacket::from_samples`].
    pub fn sent_packet(&self, index: usize) -> UsbPacket {
        UsbPacket::from_samples(&self.sent[index], self.bit_clocks)
    }

    /// Clocks at which both sides drove the pair.
    pub fn collision_count(&self) -> usize {
        self.collision_count
    }

    /// One clock: resolves the pair and drives the chip's inputs.
    ///
    /// # Panics
    ///
    /// When the device drives one line of the pair and not the other.
    pub fn clock(&mut self, chip: &mut Chip<'_>) {
        let mask = 0b11 << self.d_minus;
        let host = self.drive.pop_front();
        let pair = match (chip.uio_oe & mask) >> self.d_minus {
            // The device's pull-up on D- keeps the idle pair at J.
            0b00 => self.release(host.unwrap_or(J)),
            0b11 => self.record((chip.uio_out & mask) >> self.d_minus, host),
            _ => panic!("the device drives one line of the pair"),
        };
        chip.uio_in = (chip.uio_in & !mask) | pair << self.d_minus;
    }
}

impl UsbHost {
    /// The device leaves the pair to the host. Returns the pair.
    fn release(&mut self, pair: u8) -> u8 {
        self.device_drives = false;
        pair
    }

    /// The device drives the pair. Returns the pair.
    fn record(&mut self, pair: u8, host: Option<u8>) -> u8 {
        self.collision_count += usize::from(host.is_some());
        if !self.device_drives {
            self.sent.push(Vec::new());
        }
        self.device_drives = true;
        self.sent.last_mut().expect("a packet").push(pair);
        pair
    }
}
