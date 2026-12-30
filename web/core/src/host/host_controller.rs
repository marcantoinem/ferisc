//! The registers of the chip, over SPI.

use super::register::Register;
use crate::chip::{ChipDriver, HostPins};

/// System clock half periods per SCK half period: 4 is SCK at clk / 8, what
/// the datasheet guarantees.
const SCK_HALF_PERIOD_EDGES: usize = 4;

/// CS stays high for 4 cycles after a transaction.
const DESELECTED_EDGES: usize = 8;

/// `EXEC` runs its instruction within 4 cycles.
const EXEC_EDGES: usize = 8;

const COMMAND_BITS: u32 = 8;
const DUMMY_BITS: u32 = 8;
const WORD_BITS: u32 = 32;

/// Words of instruction memory that one page shows.
const PAGE_WORDS: usize = 32;

/// `IMEM_PAGE` as it is after reset: page 0 of all four memories.
const FIRST_PAGE_OF_ALL: u32 = 0xF0;

/// More words than any FIFO holds: a drain ends even on a FIFO that a
/// program keeps filling.
const DRAIN_LIMIT_WORDS: usize = 64;

/// A host waiting: CS high, SCK low.
const DESELECTED: HostPins = HostPins {
    sck: false,
    cs_n: true,
    mosi: 0,
};
/// CS low, SCK low.
const SELECTED: HostPins = HostPins {
    sck: false,
    cs_n: false,
    mosi: 0,
};

/// Controls the chip through its registers, on the system clock.
pub struct HostController<'a, C: ChipDriver> {
    chip: &'a mut C,
}

impl<'a, C: ChipDriver> HostController<'a, C> {
    pub fn new(chip: &'a mut C) -> Self {
        HostController { chip }
    }

    pub fn write(&mut self, register: Register, value: u32) {
        self.write_all(register, &[value]);
    }

    pub fn read(&mut self, register: Register) -> u32 {
        self.select(u32::from(register.to_address()));
        self.shift(0, DUMMY_BITS);
        let value = self.shift(0, WORD_BITS);
        self.deselect();
        value
    }

    /// Loads `words` at `origin` in the memories of the state machines of
    /// `mask`.
    pub fn load(&mut self, mask: u8, words: &[u32], origin: usize) {
        let mut address = origin;
        let mut rest = words;
        while !rest.is_empty() {
            let (page, offset) = (address / PAGE_WORDS, address % PAGE_WORDS);
            let (now, later) = rest.split_at(rest.len().min(PAGE_WORDS - offset));
            self.write(Register::IMEM_PAGE, u32::from(mask & 15) << 4 | page as u32);
            self.write_all(Register::memory_word(offset as u8), now);
            address += now.len();
            rest = later;
        }
        self.write(Register::IMEM_PAGE, FIRST_PAGE_OF_ALL);
    }

    /// Runs one instruction on a state machine now.
    pub fn execute(&mut self, state_machine: u8, instruction: u32) {
        self.write(Register::exec(state_machine), instruction);
        self.wait(EXEC_EDGES);
    }

    /// Enables the state machines of the mask `enable`, and stops the others.
    pub fn control(&mut self, enable: u8) {
        self.write(Register::CTRL, u32::from(enable & 15));
    }

    /// Writes words to a TX FIFO until it is full; the result is how many
    /// went in.
    pub fn push_all(&mut self, state_machine: u8, words: &[u32]) -> usize {
        for (count, &word) in words.iter().enumerate() {
            if self.is_set(Register::FSTAT, 16 + state_machine) {
                return count;
            }
            self.write(Register::txf(state_machine), word);
        }
        words.len()
    }

    /// Reads an RX FIFO until it is empty.
    pub fn drain(&mut self, state_machine: u8) -> Vec<u32> {
        let mut words = Vec::new();
        while words.len() < DRAIN_LIMIT_WORDS && !self.is_set(Register::FSTAT, 8 + state_machine) {
            words.push(self.read(Register::rxf(state_machine)));
        }
        words
    }
}

impl<C: ChipDriver> HostController<'_, C> {
    fn write_all(&mut self, first: Register, words: &[u32]) {
        self.select(1 << 7 | u32::from(first.to_address()));
        for &word in words {
            self.shift(word, WORD_BITS);
        }
        self.deselect();
    }

    fn is_set(&mut self, register: Register, bit: u8) -> bool {
        self.read(register) >> bit & 1 == 1
    }

    fn select(&mut self, command: u32) {
        self.drive(SELECTED, SCK_HALF_PERIOD_EDGES);
        self.shift(command, COMMAND_BITS);
    }

    /// Ends on a low system clock.
    fn deselect(&mut self) {
        self.drive(SELECTED, SCK_HALF_PERIOD_EDGES);
        self.drive(DESELECTED, DESELECTED_EDGES);
        if self.chip.state().clock_high {
            self.chip.drive_clock();
        }
    }

    /// One SCK period per bit, most significant first: MOSI changes while
    /// SCK is low, MISO is sampled just before the rising edge.
    fn shift(&mut self, value: u32, bit_count: u32) -> u32 {
        (0..bit_count).rev().fold(0, |read, bit| {
            read << 1 | self.exchange_bit(value >> bit & 1)
        })
    }

    fn exchange_bit(&mut self, mosi: u32) -> u32 {
        self.drive(HostPins { mosi, ..SELECTED }, SCK_HALF_PERIOD_EDGES);
        let miso = self.chip.state().miso & 1;
        self.drive(
            HostPins {
                mosi,
                sck: true,
                ..SELECTED
            },
            SCK_HALF_PERIOD_EDGES,
        );
        miso
    }

    fn drive(&mut self, pins: HostPins, clock_edges: usize) {
        self.chip.drive_host(pins);
        self.wait(clock_edges);
    }

    fn wait(&mut self, clock_edges: usize) {
        (0..clock_edges).for_each(|_| self.chip.drive_clock());
    }
}
