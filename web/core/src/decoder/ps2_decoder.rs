//! PS/2.

use super::decoder_params::DecoderParams;
use super::frame::{Frame, FrameKind};
use crate::trace::{CycleSpan, EdgeList, LevelReader, Row};

/// A clock still for longer, 100 µs, ends a frame.
const GAP_CYCLES: u64 = 6000;

/// Decodes what a PS/2 device sends: 11 bits read on the clock's falling
/// edges, start 0, 8 data bits least significant first, odd parity, stop 1.
pub struct Ps2Decoder {
    clock: Row,
    data: Row,
    last_fall: Option<u64>,
    first_cycle: u64,
    /// The bits of the frame so far, the start bit in bit 0.
    bits: u32,
    bit_count: u32,
}

impl Ps2Decoder {
    pub fn new(params: DecoderParams) -> Self {
        Ps2Decoder {
            clock: params.row("clock"),
            data: params.row("data"),
            last_fall: None,
            first_cycle: 0,
            bits: 0,
            bit_count: 0,
        }
    }

    pub fn decode(mut self, levels: &impl LevelReader, span: CycleSpan) -> Vec<Frame> {
        let edges = EdgeList::from_levels(levels, self.clock, span.after_first());
        let falls = edges.as_slice().iter().filter(|edge| edge.level == 0);
        falls
            .filter_map(|fall| self.read_bit(levels.read_level(self.data, fall.cycle), fall.cycle))
            .collect()
    }
}

impl Ps2Decoder {
    fn read_bit(&mut self, bit: u32, cycle: u64) -> Option<Frame> {
        let last_fall = self.last_fall.replace(cycle);
        if last_fall.is_some_and(|fall| cycle - fall > GAP_CYCLES) {
            self.bit_count = 0;
        }
        match (self.bit_count, bit) {
            (0, 0) => self.start(cycle),
            (0, _) => {}
            _ => self.push(bit),
        }
        (self.bit_count == 11).then(|| self.take_frame(cycle))
    }

    fn start(&mut self, cycle: u64) {
        (self.first_cycle, self.bits, self.bit_count) = (cycle, 0, 1);
    }

    fn push(&mut self, bit: u32) {
        self.bits |= bit << self.bit_count;
        self.bit_count += 1;
    }

    fn take_frame(&mut self, last_cycle: u64) -> Frame {
        self.bit_count = 0;
        let value = self.bits >> 1 & 0xFF;
        let (parity, stop) = (self.bits >> 9 & 1, self.bits >> 10);
        let span = CycleSpan::new(self.first_cycle, last_cycle + 1);
        match ((value.count_ones() + parity) & 1, stop) {
            (1, 1) => Frame::with_value(span, FrameKind::Data, format!("{value:02x}"), value),
            _ => Frame::with_value(span, FrameKind::Error, format!("{value:02x} bad"), value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::RunLevelReader;
    use serde_json::json;

    /// The bits on DATA, 40 cycles each, CLK low in the middle of each;
    /// after the first `early_count`, both lines rest for `gap_cycles`.
    fn texts(bits: &[u32], early_count: usize, gap_cycles: u64) -> Vec<String> {
        let (mut clock, mut data) = (vec![(1, 100)], vec![(1, 100)]);
        for (index, &bit) in bits.iter().enumerate() {
            let rest_cycles = gap_cycles * u64::from(index == early_count);
            data.extend([(1, rest_cycles), (bit, 40)]);
            clock.extend([(1, rest_cycles + 10), (0, 20), (1, 10)]);
        }
        let levels = RunLevelReader::new(&[(108, &data), (109, &clock)]);
        let setup = json!({"data": 108, "clock": 109});
        let decoder = Ps2Decoder::new(DecoderParams::from_value(&setup));
        let frames = decoder.decode(&levels, CycleSpan::new(0, levels.length_cycles()));
        frames.into_iter().map(|frame| frame.text).collect()
    }

    /// 0x1C, three ones, has a parity bit of 0.
    const FRAME: [u32; 11] = [0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 1];

    #[test]
    fn a_scan_code_is_read() {
        assert_eq!(texts(&FRAME, 0, 0), ["1c"]);
    }

    #[test]
    fn a_wrong_parity_is_bad() {
        let mut bits = FRAME;
        bits[9] = 1;
        assert_eq!(texts(&bits, 0, 0), ["1c bad"]);
    }

    #[test]
    fn a_start_bit_is_low() {
        let bits: Vec<u32> = [1].into_iter().chain(FRAME).collect();
        assert_eq!(texts(&bits, 0, 0), ["1c"]);
    }

    #[test]
    fn a_gap_drops_the_bits_before_it() {
        let bits: Vec<u32> = [0, 1].into_iter().chain(FRAME).collect();
        assert_eq!(texts(&bits, 2, 7000), ["1c"]);
    }
}
