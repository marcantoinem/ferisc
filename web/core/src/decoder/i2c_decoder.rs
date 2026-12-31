use super::decoder_params::DecoderParams;
use super::frame::{Frame, FrameKind};
use crate::trace::{CycleSpan, LevelReader, Row};
use crate::words::Number;

const BYTE_BITS: u32 = 8;

/// Decodes the transfers of an I2C bus.
pub struct I2cDecoder {
    scl: Row,
    sda: Row,
    /// The byte being read, between a START and a STOP.
    byte: Option<PartialByte>,
}

/// What the two lines do at a cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BusEvent {
    Start,
    Stop,
    Bit(u32),
}

/// A byte whose last bits are still to come.
#[derive(Clone, Copy, Debug, Default)]
struct PartialByte {
    /// It is the first after a START.
    is_address: bool,
    bit_count: u32,
    first_cycle: u64,
    value: u32,
}

impl I2cDecoder {
    pub fn new(params: DecoderParams) -> Self {
        I2cDecoder {
            scl: params.row("scl"),
            sda: params.row("sda"),
            byte: None,
        }
    }

    pub fn decode(mut self, levels: &impl LevelReader, span: CycleSpan) -> Vec<Frame> {
        let mut frames = Vec::new();
        for cycle in span.after_first().cycles() {
            let event = self.event_at(levels, cycle);
            frames.extend(event.and_then(|event| self.read_event(event, cycle)));
        }
        frames
    }
}

impl I2cDecoder {
    fn event_at(&self, levels: &impl LevelReader, cycle: u64) -> Option<BusEvent> {
        let around = |row| {
            (
                levels.read_level(row, cycle - 1),
                levels.read_level(row, cycle),
            )
        };
        match (around(self.scl), around(self.sda)) {
            ((1, 1), (1, 0)) => Some(BusEvent::Start),
            ((1, 1), (0, 1)) => Some(BusEvent::Stop),
            ((0, 1), (_, sda)) => Some(BusEvent::Bit(sda)),
            _ => None,
        }
    }

    fn read_event(&mut self, event: BusEvent, cycle: u64) -> Option<Frame> {
        match event {
            BusEvent::Start => Some(self.read_control("S", cycle, Some(PartialByte::address()))),
            BusEvent::Stop => Some(self.read_control("P", cycle, None)),
            BusEvent::Bit(bit) => self.read_bit(bit, cycle),
        }
    }

    /// The START or STOP `text`, after which `byte` is read.
    fn read_control(&mut self, text: &str, cycle: u64, byte: Option<PartialByte>) -> Frame {
        self.byte = byte;
        let span = CycleSpan::new(cycle, cycle + 1);
        Frame::without_value(span, FrameKind::Control, text.to_string())
    }

    /// The byte that ends with this bit, its acknowledge.
    fn read_bit(&mut self, bit: u32, cycle: u64) -> Option<Frame> {
        let byte = self.byte.as_mut()?;
        if byte.bit_count < BYTE_BITS {
            byte.push(bit, cycle);
            return None;
        }
        let frame = byte.to_frame(bit, cycle);
        *byte = PartialByte::default();
        Some(frame)
    }
}

impl PartialByte {
    fn address() -> Self {
        PartialByte {
            is_address: true,
            ..PartialByte::default()
        }
    }

    fn push(&mut self, bit: u32, cycle: u64) {
        if self.bit_count == 0 {
            self.first_cycle = cycle;
        }
        self.value = self.value << 1 | bit;
        self.bit_count += 1;
    }

    fn to_frame(self, acknowledge: u32, cycle: u64) -> Frame {
        let (kind, answer) = match acknowledge {
            0 => (FrameKind::Acknowledged, "A"),
            _ => (FrameKind::NotAcknowledged, "N"),
        };
        let span = CycleSpan::new(self.first_cycle, cycle + 1);
        Frame::with_value(
            span,
            kind,
            format!("{} {answer}", self.to_text()),
            self.value,
        )
    }

    fn to_text(self) -> String {
        match (self.is_address, self.value & 1) {
            (false, _) => Number::from_value(self.value).to_byte_label(),
            (true, 0) => format!("W {:02x}", self.value >> 1),
            (true, _) => format!("R {:02x}", self.value >> 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::RunLevelReader;
    use serde_json::json;

    /// START, bytes of nine bits, STOP; SDA changes while SCL is low.
    fn texts(bytes: &[u32]) -> Vec<String> {
        let (mut scl, mut sda) = (vec![(1, 4)], vec![(1, 2), (0, 2)]);
        for bit in bytes
            .iter()
            .flat_map(|byte| (0..9).rev().map(move |index| byte >> index & 1))
        {
            scl.extend([(0, 2), (1, 2)]);
            sda.push((bit, 4));
        }
        scl.extend([(0, 2), (1, 6)]);
        sda.extend([(0, 4), (1, 4)]);
        let levels = RunLevelReader::new(&[(1, &scl), (0, &sda)]);
        let setup = json!({"scl": 1, "sda": 0});
        let decoder = I2cDecoder::new(DecoderParams::from_value(&setup));
        let frames = decoder.decode(&levels, CycleSpan::new(0, levels.length_cycles()));
        frames.into_iter().map(|frame| frame.text).collect()
    }

    #[test]
    fn a_write_is_read_with_its_acknowledges() {
        assert_eq!(
            texts(&[0x84 << 1, 0x41 << 1 | 1]),
            ["S", "W 42 A", "41 'A' N", "P"]
        );
    }

    #[test]
    fn a_read_has_its_address() {
        assert_eq!(texts(&[0x85 << 1]), ["S", "R 42 A", "P"]);
    }
}
