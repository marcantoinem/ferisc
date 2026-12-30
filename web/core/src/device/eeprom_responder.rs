//! An I2C EEPROM.

use super::device_params::DeviceParams;
use super::responder::{PadDrive, Responder, ResponderState};

const MEMORY_BYTES: usize = 256;

/// A byte never written.
const ERASED: u8 = 0xFF;

/// Where the EEPROM is in a transfer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    /// Waits for a START.
    Idle,
    /// The address byte.
    Address,
    /// The word address of a write.
    WordAddress,
    /// Bytes written from the word address on.
    Write,
    /// Bytes read from the word address on.
    Read,
}

/// A 24C02: 256 bytes on I2C, written from a word address, read from it on
/// (after a repeated START, or straight on). It takes no time to write.
pub struct EepromResponder {
    sda_bit: u32,
    scl_bit: u32,
    /// Its I2C address, 7 bits.
    address: u8,
    /// `drives`: SDA alone. `memory`: up to the last byte given or written.
    state: ResponderState,
    word_address: u8,
    phase: Phase,
    /// What follows the acknowledge of the byte.
    next_phase: Phase,
    /// SCL rises in the byte so far: 1 to 8 the bits, 9 the acknowledge.
    rise_count: u8,
    byte: u8,
    /// The controller acknowledged the byte it read.
    is_acknowledged: bool,
    /// SDA and SCL at the last cycle.
    last_levels: Option<(u32, u32)>,
}

impl EepromResponder {
    /// `content`: the low byte of each word, from address 0; it stops at the
    /// end of the memory.
    pub fn new(params: DeviceParams, content: Vec<u32>) -> Self {
        let (sda, scl) = (params.number("sda") & 15, params.number("scl") & 15);
        EepromResponder {
            sda_bit: sda,
            scl_bit: scl,
            address: params.number("address") as u8 & 0x7F,
            state: ResponderState {
                drives: vec![PadDrive {
                    gpio: sda,
                    level: None,
                }],
                log: Vec::new(),
                memory: content
                    .iter()
                    .take(MEMORY_BYTES)
                    .map(|&word| word as u8)
                    .collect(),
            },
            word_address: 0,
            phase: Phase::Idle,
            next_phase: Phase::Idle,
            rise_count: 0,
            byte: 0,
            is_acknowledged: false,
            last_levels: None,
        }
    }
}

impl Responder for EepromResponder {
    fn respond(&mut self, pins: u32) {
        let (sda, scl) = (pins >> self.sda_bit & 1, pins >> self.scl_bit & 1);
        let Some((last_sda, last_scl)) = self.last_levels.replace((sda, scl)) else {
            return;
        };
        match (last_scl, scl) {
            // SDA moves while SCL is high: START when it falls, else STOP.
            (1, 1) if sda != last_sda => self.start_or_stop(sda),
            (0, 1) if self.phase != Phase::Idle => self.rise(sda),
            (1, 0) if self.phase != Phase::Idle => self.fall(),
            _ => {}
        }
    }

    fn state(&self) -> &ResponderState {
        &self.state
    }
}

impl EepromResponder {
    fn start_or_stop(&mut self, sda: u32) {
        self.pull_low(false);
        self.start_byte();
        self.phase = match sda {
            0 => Phase::Address,
            _ => Phase::Idle,
        };
    }

    fn start_byte(&mut self) {
        self.rise_count = 0;
        self.byte = 0;
    }

    /// Drives SDA low, or lets it go.
    fn pull_low(&mut self, is_low: bool) {
        self.state.drives[0].level = is_low.then_some(0);
    }

    fn rise(&mut self, sda: u32) {
        self.rise_count += 1;
        match (self.phase, self.rise_count) {
            (Phase::Read, 9) => self.is_acknowledged = sda == 0,
            (Phase::Read, _) | (_, 9..) => {}
            _ => self.byte = self.byte << 1 | sda as u8,
        }
    }

    fn fall(&mut self) {
        match (self.phase, self.rise_count) {
            (Phase::Read, 1..=7) => self.send_bit(self.rise_count),
            (Phase::Read, 8) => self.pull_low(false),
            (Phase::Read, 9) => self.end_read_byte(),
            (Phase::Address, 8) => self.take_address(),
            (Phase::WordAddress, 8) => self.take_word_address(),
            (Phase::Write, 8) => self.write_byte(),
            (_, 9) => self.end_byte(),
            _ => {}
        }
    }

    /// Drives a bit of the byte at the word address, the most significant
    /// being 0.
    fn send_bit(&mut self, position: u8) {
        self.pull_low(self.byte_at_word_address() >> (7 - position) & 1 == 0);
    }

    fn byte_at_word_address(&self) -> u8 {
        self.state
            .memory
            .get(usize::from(self.word_address))
            .copied()
            .unwrap_or(ERASED)
    }

    fn acknowledge(&mut self, next_phase: Phase) {
        self.pull_low(true);
        self.next_phase = next_phase;
    }

    fn take_address(&mut self) {
        match (self.byte >> 1 == self.address, self.byte & 1) {
            (false, _) => self.phase = Phase::Idle,
            (true, 0) => self.acknowledge(Phase::WordAddress),
            (true, _) => self.acknowledge(Phase::Read),
        }
    }

    fn take_word_address(&mut self) {
        self.word_address = self.byte;
        self.acknowledge(Phase::Write);
    }

    fn write_byte(&mut self) {
        let index = usize::from(self.word_address);
        self.state
            .log
            .push(format!("write [0x{index:02x}] = 0x{:02x}", self.byte));
        let length = self.state.memory.len().max(index + 1);
        self.state.memory.resize(length, ERASED);
        self.state.memory[index] = self.byte;
        self.word_address = self.word_address.wrapping_add(1);
        self.acknowledge(Phase::Write);
    }

    /// After the acknowledge of a byte that the EEPROM took.
    fn end_byte(&mut self) {
        self.start_byte();
        self.phase = self.next_phase;
        match self.phase {
            Phase::Read => self.send_bit(0),
            _ => self.pull_low(false),
        }
    }

    /// After the acknowledge of a byte that the controller read: it reads
    /// the next one, or stops here.
    fn end_read_byte(&mut self) {
        let last = match self.is_acknowledged {
            true => "",
            false => ", NACK: the last",
        };
        let (address, byte) = (self.word_address, self.byte_at_word_address());
        self.state
            .log
            .push(format!("read [0x{address:02x}] → 0x{byte:02x}{last}"));
        self.word_address = self.word_address.wrapping_add(1);
        self.rise_count = 0;
        match self.is_acknowledged {
            true => self.send_bit(0),
            false => self.stop_reading(),
        }
    }

    fn stop_reading(&mut self) {
        self.pull_low(false);
        self.phase = Phase::Idle;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// An I2C controller on paper, with the EEPROM's pull on the bus, 4
    /// cycles a phase. SDA is GPIO 0, SCL GPIO 1.
    struct Bus {
        eeprom: EepromResponder,
        sda: u32,
        scl: u32,
    }

    impl Bus {
        fn new() -> Self {
            let setup = json!({"sda": 0, "scl": 1, "address": 0x50});
            let eeprom = EepromResponder::new(DeviceParams::from_value(&setup), Vec::new());
            Bus {
                eeprom,
                sda: 1,
                scl: 1,
            }
        }

        fn sda_level(&self) -> u32 {
            self.eeprom.state().drives[0].level.unwrap_or(self.sda)
        }

        fn set(&mut self, sda: u32, scl: u32) {
            (self.sda, self.scl) = (sda, scl);
            for _ in 0..4 {
                self.eeprom.respond(self.sda_level() | self.scl << 1);
            }
        }

        fn start(&mut self) {
            [(1, 1), (0, 1), (0, 0)]
                .into_iter()
                .for_each(|(sda, scl)| self.set(sda, scl));
        }

        fn stop(&mut self) {
            [(0, 0), (0, 1), (1, 1)]
                .into_iter()
                .for_each(|(sda, scl)| self.set(sda, scl));
        }

        /// Nine bits, most significant first; the result is the nine levels
        /// while SCL is high.
        fn exchange(&mut self, bits: u32) -> u32 {
            (0..9).rev().fold(0, |levels, index| {
                let sda = bits >> index & 1;
                self.set(sda, 0);
                self.set(sda, 1);
                let level = self.sda_level();
                self.set(sda, 0);
                levels << 1 | level
            })
        }

        /// Sends a byte; the result says whether it was acknowledged.
        fn send(&mut self, byte: u8) -> bool {
            self.exchange(u32::from(byte) << 1 | 1) & 1 == 0
        }

        fn read(&mut self, acknowledge: bool) -> u8 {
            (self.exchange(0x1FE | u32::from(!acknowledge)) >> 1) as u8
        }
    }

    #[test]
    fn what_is_written_is_read_back() {
        let mut bus = Bus::new();
        bus.start();
        assert!(
            [0xA0, 0x10, b'h', b'i']
                .into_iter()
                .all(|byte| bus.send(byte))
        );
        bus.stop();
        bus.start();
        assert!([0xA0, 0x10].into_iter().all(|byte| bus.send(byte)));
        bus.start();
        assert!(bus.send(0xA1));
        assert_eq!([bus.read(true), bus.read(false)], *b"hi");
        bus.stop();
        let state = bus.eeprom.state();
        let log = [
            "write [0x10] = 0x68",
            "write [0x11] = 0x69",
            "read [0x10] → 0x68",
            "read [0x11] → 0x69, NACK: the last",
        ];
        assert_eq!(state.log, log);
        assert_eq!(state.drives[0].level, None, "it lets go of SDA");
    }

    #[test]
    fn the_memory_before_the_first_write_is_erased() {
        let mut bus = Bus::new();
        bus.start();
        assert!([0xA0, 2, 7].into_iter().all(|byte| bus.send(byte)));
        assert_eq!(bus.eeprom.state().memory, [ERASED, ERASED, 7]);
    }

    #[test]
    fn another_address_is_not_acknowledged() {
        let mut bus = Bus::new();
        bus.start();
        assert!(!bus.send(0xA2));
        assert!(!bus.send(0x10), "nor what follows it");
    }
}
