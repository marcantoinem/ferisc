use crate::Chip;
use std::collections::VecDeque;

/// An N64 or GameCube controller on GPIO 0, open drain with a pull-up.
///
/// It times the low part of each of the console's bits (under 2 us: a 1).
/// 2 us after the stop bit of a command it answers with its bytes, 1 us or
/// 3 us low a bit, and a 2 us low stop bit.
pub struct JoybusPad {
    us: u64,
    line: bool,
    fell_at: u64,
    /// Arrival Usage: the bits of the command being received.
    bits: Vec<bool>,
    /// Arrival Usage: every command received.
    commands: Vec<u32>,
    /// What to drive (true: low), each until a cycle. Arrival Usage.
    schedule: VecDeque<(bool, u64)>,
}

impl JoybusPad {
    /// A controller that counts `us` system clocks a microsecond.
    pub fn new(us: u64) -> Self {
        JoybusPad {
            us,
            line: true,
            fell_at: 0,
            bits: Vec::new(),
            commands: Vec::new(),
            schedule: VecDeque::new(),
        }
    }

    /// The bytes sent for `command`: info, N64 state or GameCube poll.
    ///
    /// # Panics
    ///
    /// For any other command.
    pub fn answer(command: u32) -> Vec<u8> {
        match command {
            0x00 => vec![0x05, 0x00, 0x02],
            0x01 => vec![0x80, 0x10, 0x7F, 0x81],
            0x40_0300 => vec![0x01, 0x80, 0x80, 0x80, 0x7F, 0x7F, 0x10, 0x20],
            other => panic!("unexpected command {other:x}"),
        }
    }

    /// The commands of the console so far.
    pub fn commands(&self) -> &[u32] {
        &self.commands
    }

    /// One system clock: reads the console's level and sets the line.
    ///
    /// # Panics
    ///
    /// When a command is unknown or has no stop bit.
    pub fn clock(&mut self, chip: &mut Chip<'_>, cycle: u64) {
        let console_pulls = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
        let is_past = |&mut (_, until): &mut (bool, u64)| cycle >= until;
        while self.schedule.pop_front_if(is_past).is_some() {}
        let scheduled = self.schedule.front().map(|&(low, _)| low);
        if scheduled.is_none() {
            self.listen(cycle, !console_pulls);
        }
        let pulls = scheduled.unwrap_or(false);
        chip.uio_in = (chip.uio_in & !1) | u8::from(!(console_pulls || pulls));
    }
}

impl JoybusPad {
    fn listen(&mut self, cycle: u64, line: bool) {
        match (self.line, line) {
            (true, false) => self.fell_at = cycle,
            (false, true) => self.take_bit(cycle),
            _ => {}
        }
        self.line = line;
    }

    /// The line rises at `cycle`: a bit, or the stop bit, has ended.
    fn take_bit(&mut self, cycle: u64) {
        self.bits.push(cycle - self.fell_at < 2 * self.us);
        let bit_count = self.command_bit_count();
        if self.bits.len() <= bit_count {
            return;
        }
        assert!(self.bits[bit_count], "stop bit");
        let command = Self::number(&self.bits[..bit_count]);
        self.commands.push(command);
        self.bits.clear();
        self.schedule_answer(command, cycle + 2 * self.us);
    }

    /// Length of the command, from its first byte: 0x40 has two more bytes.
    fn command_bit_count(&self) -> usize {
        match self.bits.get(..8) {
            Some(first) if Self::number(first) == 0x40 => 24,
            _ => 8,
        }
    }

    fn number(bits: &[bool]) -> u32 {
        bits.iter().fold(0, |n, &bit| n << 1 | u32::from(bit))
    }

    fn schedule_answer(&mut self, command: u32, start: u64) {
        let mut at = start;
        let bytes = Self::answer(command);
        for bit in crate::BitOrder::MsbFirst.to_bits(&bytes) {
            let low = if bit { 1 } else { 3 };
            self.schedule.push_back((false, at));
            self.schedule.push_back((true, at + low * self.us));
            at += 4 * self.us;
        }
        self.schedule.push_back((false, at));
        self.schedule.push_back((true, at + 2 * self.us));
        self.schedule.push_back((false, at + 3 * self.us));
    }
}
