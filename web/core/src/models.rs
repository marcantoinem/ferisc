//! Devices that answer: models that watch the pads every cycle and drive
//! them back, as a real part on the board would. The run goes in short
//! steps of [`STEP`] cycles: the model reads each cycle of a step from the
//! trace, and what it drives applies from the end of the step, so it
//! answers within `STEP` cycles (67 ns), sooner than a real part's output
//! delay.
//!
//! A model drives a pad by playing a level on it with no end (see
//! `Chip::pad_wave`): on an open-drain bus pad a low level pulls the
//! bus low, as an open-drain output does.

use serde_json::{Value, json};

use crate::chip::Chip;
use crate::words;

/// Cycles between two looks of a model at the pads.
pub const STEP: u32 = 4;

pub trait Model {
    /// One cycle of the pads: the first trace word (GPIO 0..7 at bit 0).
    fn see(&mut self, pins: u32);
    /// The pads it drives now: (gpio, level), or None where it lets go.
    fn drives(&self) -> Vec<(u32, Option<u32>)>;
    /// What it did, a line a transfer.
    fn log(&self) -> Vec<String>;
    /// Its memory after the run, for a check.
    fn memory(&self) -> Vec<u32>;
}

/// The catalog entries of the devices that answer (see devices.rs).
pub fn catalog() -> Vec<Value> {
    let pin = |key: &str, label: &str, value: u32| json!({"key": key, "label": label, "kind": "pin", "value": value});
    let num = |key: &str, label: &str, value: u32| json!({"key": key, "label": label, "kind": "num", "value": value});
    vec![json!({"type": "i2c-eeprom", "name": "I2C EEPROM (24C02)", "answers": true, "params": [
        pin("sda", "SDA pin", 0), pin("scl", "SCL pin", 1), num("address", "address (7 bits)", 0x50),
        {"key": "data", "label": "memory from 0", "kind": "text", "value": "'ferisc'"}]})]
}

/// The model of a device setup, when it is one that answers.
pub fn new(p: &Value) -> Option<Box<dyn Model>> {
    let num = |key: &str| match &p[key] {
        Value::Number(n) => n.as_u64().unwrap_or(0) as u32,
        Value::String(s) => words::number(s).unwrap_or(0),
        _ => 0,
    };
    match p["type"].as_str()? {
        "i2c-eeprom" => {
            let mut e = Eeprom::new(num("sda") & 15, num("scl") & 15, num("address") as u8 & 0x7F);
            for (i, b) in words::parse(p["data"].as_str().unwrap_or("")).iter().take(256).enumerate() {
                e.mem[i] = *b as u8;
                e.used = e.used.max(i + 1);
            }
            Some(Box::new(e))
        }
        _ => None,
    }
}

/// Runs `cycles` cycles with `model` on the board, in steps; stops at the
/// breakpoint as `Chip::run`. Returns the cycles run.
pub fn run(chip: &mut impl Chip, model: &mut dyn Model, cycles: u32, bp: Option<(u8, u8)>) -> u32 {
    let mut driven: Vec<(u32, Option<u32>)> = Vec::new();
    let mut done = 0;
    while done < cycles {
        let want = model.drives();
        for &(gpio, level) in &want {
            if !driven.contains(&(gpio, level)) {
                match level {
                    Some(v) => chip.pad_wave(gpio, &[(1 << 30) << 1 | (v & 1)], 0),
                    None => chip.pad_wave(gpio, &[], 0),
                }
            }
        }
        driven = want;
        let step = STEP.min(cycles - done);
        let end = chip.trace_written();
        let ran = chip.run(step, bp);
        for pins in chip.trace_pins(end, end + u64::from(ran)) {
            model.see(pins);
        }
        done += ran;
        if ran < step {
            break;
        }
    }
    // Let go of the pads: what is left of the run is the chip's alone.
    for (gpio, level) in driven {
        if level.is_some() {
            chip.pad_wave(gpio, &[], 0);
        }
    }
    done
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Waits for a START.
    Idle,
    /// The address byte.
    Address,
    /// The word address of a write.
    Word,
    /// Bytes written from the word address on.
    Write,
    /// Bytes read from the word address on.
    Read,
}

/// A 24C02: 256 bytes on I2C, written from a word address, read from it
/// on (after a repeated START, or straight on). No write cycle time.
pub struct Eeprom {
    sda: u32,
    scl: u32,
    address: u8,
    mem: [u8; 256],
    /// Bytes the memory check shows: those given, and up to the last written.
    used: usize,
    ptr: u8,
    phase: Phase,
    /// What follows the acknowledged address: Word or Read.
    next: Phase,
    /// SCL rises in the byte so far: 1..8 the bits, 9 the ACK.
    bits: u8,
    byte: u8,
    /// The controller acknowledged the byte it read.
    acked: bool,
    pull: bool,
    last: Option<(u32, u32)>,
    log: Vec<String>,
}

impl Eeprom {
    pub fn new(sda: u32, scl: u32, address: u8) -> Eeprom {
        Eeprom {
            sda, scl, address, mem: [0xFF; 256], used: 0, ptr: 0, phase: Phase::Idle, next: Phase::Idle,
            bits: 0, byte: 0, acked: false, pull: false, last: None, log: Vec::new(),
        }
    }

    /// Drives bit `7 - k` of the byte at the pointer: a 0 pulls SDA low.
    fn send(&mut self, k: u8) {
        self.pull = (self.mem[self.ptr as usize] >> (7 - k)) & 1 == 0;
    }
}

impl Model for Eeprom {
    fn see(&mut self, pins: u32) {
        let (sda, scl) = (pins >> self.sda & 1, pins >> self.scl & 1);
        let Some((sda0, scl0)) = self.last.replace((sda, scl)) else { return };
        if scl == 1 && scl0 == 1 && sda != sda0 {
            // SDA moves while SCL is high: START (falls) or STOP (rises).
            self.pull = false;
            self.bits = 0;
            self.byte = 0;
            self.phase = if sda == 0 { Phase::Address } else { Phase::Idle };
            return;
        }
        if self.phase == Phase::Idle {
            return;
        }
        if scl == 1 && scl0 == 0 {
            self.bits += 1;
            if self.bits <= 8 && self.phase != Phase::Read {
                self.byte = self.byte << 1 | sda as u8;
            }
            if self.bits == 9 && self.phase == Phase::Read {
                self.acked = sda == 0;
            }
        } else if scl == 0 && scl0 == 1 {
            match (self.bits, self.phase) {
                (8, Phase::Read) => self.pull = false,
                (1..=7, Phase::Read) => self.send(self.bits),
                (8, Phase::Address) => {
                    if self.byte >> 1 == self.address {
                        self.pull = true;
                        self.next = if self.byte & 1 == 1 { Phase::Read } else { Phase::Word };
                    } else {
                        self.phase = Phase::Idle;
                    }
                }
                (8, Phase::Word) => {
                    self.ptr = self.byte;
                    self.pull = true;
                    self.next = Phase::Write;
                }
                (8, Phase::Write) => {
                    self.log.push(format!("write [0x{:02x}] = 0x{:02x}", self.ptr, self.byte));
                    self.mem[self.ptr as usize] = self.byte;
                    self.used = self.used.max(self.ptr as usize + 1);
                    self.ptr = self.ptr.wrapping_add(1);
                    self.pull = true;
                    self.next = Phase::Write;
                }
                (9, Phase::Read) => {
                    self.log.push(format!("read [0x{:02x}] → 0x{:02x}{}", self.ptr, self.mem[self.ptr as usize], if self.acked { "" } else { ", NACK: the last" }));
                    self.ptr = self.ptr.wrapping_add(1);
                    self.bits = 0;
                    if self.acked {
                        self.send(0);
                    } else {
                        self.pull = false;
                        self.phase = Phase::Idle;
                    }
                }
                (9, _) => {
                    self.bits = 0;
                    self.byte = 0;
                    self.phase = self.next;
                    if self.phase == Phase::Read {
                        self.send(0);
                    } else {
                        self.pull = false;
                    }
                }
                _ => {}
            }
        }
    }

    fn drives(&self) -> Vec<(u32, Option<u32>)> {
        vec![(self.sda, self.pull.then_some(0))]
    }

    fn log(&self) -> Vec<String> {
        self.log.clone()
    }

    fn memory(&self) -> Vec<u32> {
        self.mem[..self.used].iter().map(|&b| u32::from(b)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An I2C controller on paper: the levels of SDA (bit 0) and SCL (bit 1)
    /// a cycle at a time, with the EEPROM's pull on the bus, 4 cycles a phase.
    struct Bus {
        e: Eeprom,
        sda: u32,
        scl: u32,
        read: Vec<u32>,
    }

    impl Bus {
        fn tick(&mut self, n: usize) {
            for _ in 0..n {
                let sda = if self.e.pull { 0 } else { self.sda };
                self.e.see(sda | self.scl << 1);
            }
        }
        fn level(&self) -> u32 {
            if self.e.pull { 0 } else { self.sda }
        }
        fn start(&mut self) {
            (self.sda, self.scl) = (1, 1);
            self.tick(4);
            self.sda = 0;
            self.tick(4);
            self.scl = 0;
            self.tick(4);
        }
        fn stop(&mut self) {
            self.sda = 0;
            self.tick(4);
            self.scl = 1;
            self.tick(4);
            self.sda = 1;
            self.tick(4);
        }
        /// Nine bits, MSB first; answers the nine levels read at SCL high.
        fn byte(&mut self, bits9: u32) -> u32 {
            let mut got = 0;
            for k in (0..9).rev() {
                self.sda = bits9 >> k & 1;
                self.tick(4);
                self.scl = 1;
                self.tick(2);
                got = got << 1 | self.level();
                self.tick(2);
                self.scl = 0;
                self.tick(4);
            }
            self.read.push(got);
            got
        }
    }

    #[test]
    fn writes_then_reads_back_from_a_word_address() {
        let mut bus = Bus { e: Eeprom::new(0, 1, 0x50), sda: 1, scl: 1, read: Vec::new() };
        bus.tick(4);
        bus.start();
        assert_eq!(bus.byte(0xA0 << 1 | 1) & 1, 0, "address acknowledged");
        assert_eq!(bus.byte(0x10 << 1 | 1) & 1, 0, "word address acknowledged");
        assert_eq!(bus.byte(u32::from(b'h') << 1 | 1) & 1, 0);
        assert_eq!(bus.byte(u32::from(b'i') << 1 | 1) & 1, 0);
        bus.stop();
        // Another address: no answer.
        bus.start();
        assert_eq!(bus.byte(0xA2 << 1 | 1) & 1, 1, "not this device");
        bus.stop();
        // Read: the word address, a repeated START, then two bytes, the last NACKed.
        bus.start();
        bus.byte(0xA0 << 1 | 1);
        bus.byte(0x10 << 1 | 1);
        bus.start();
        assert_eq!(bus.byte(0xA1 << 1 | 1) & 1, 0);
        assert_eq!(bus.byte(0x1FE) >> 1, u32::from(b'h'), "read, acknowledged by the controller");
        assert_eq!(bus.byte(0x1FF) >> 1, u32::from(b'i'), "read, the last");
        bus.stop();
        assert!(!bus.e.pull, "lets go of SDA");
        assert_eq!(bus.e.log(), ["write [0x10] = 0x68", "write [0x11] = 0x69", "read [0x10] → 0x68", "read [0x11] → 0x69, NACK: the last"]);
        assert_eq!(bus.e.memory().len(), 0x12);
        assert_eq!(&bus.e.memory()[0x10..], [0x68, 0x69]);
    }
}
