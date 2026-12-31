//! What every module starts from: the programs, a chip on its harness
//! with the transmitter and the receiver, and frames.

pub(crate) use ferisc::config::Pins;
pub(crate) use ferisc::programs::ethernet;
pub(crate) use ferisc_harness::{BitOrder, Chip, Crc, Harness, ManchesterCode, Reg, SmSetup, SpiTiming};
pub(crate) use marlin::spade::prelude::*;
pub(crate) use std::cell::RefCell;
pub(crate) use std::rc::Rc;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Clocks per half bit at 60 MHz.
pub(crate) const HALF: usize = 3;

/// Clocks per FIFO word on the line.
pub(crate) const WORD: u64 = 32 * 2 * HALF as u64;

pub(crate) const HIGH: u8 = 0b01;

pub(crate) const LOW: u8 = 0b10;

/// A frame from the destination address to the end of the payload.
pub(crate) fn frame(seed: u8, len: usize) -> Vec<u8> {
    let mut bytes = vec![0xFF; 6]; // broadcast
    bytes.extend([0x02, 0x00, 0x5E, 0x10, 0x00, seed]); // locally administered source
    bytes.extend([0x88, 0xB5]); // local experimental EtherType
    let mut state = u32::from(seed).wrapping_mul(0x9E37_79B9) | 1;
    while bytes.len() < len {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        bytes.push(state as u8);
    }
    bytes
}

/// Bits on the line after the start frame delimiter: the frame, then its
/// frame check sequence, highest term first.
pub(crate) fn line_bits(frame: &[u8]) -> Vec<bool> {
    let bits = BitOrder::LsbFirst.to_bits(frame);
    let fcs = !Crc::ETHERNET.remainder(&bits);
    [bits, BitOrder::MsbFirst.to_word_bits(fcs, 32)].concat()
}

pub(crate) fn preamble() -> Vec<bool> {
    BitOrder::LsbFirst.to_bits(&[0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0xD5])
}

/// FIFO words of a frame: little-endian bytes.
pub(crate) fn words(bytes: &[u8]) -> Vec<u32> {
    bytes
        .chunks(4)
        .map(|c| c.iter().rev().fold(0, |w, &b| w << 8 | u32::from(b)))
        .collect()
}

pub(crate) fn new_chip() -> Result<Harness<'static>, Box<dyn std::error::Error>> {
    let runtime = Box::leak(Box::new(SpadeRuntime::new(SpadeRuntimeOptions::default())?));
    let chip = runtime.create_model::<Chip>(&Chip::model_config())?;
    Ok(Harness::new(chip))
}

/// Transmitter on state machine 0: TD+ and TD- on GPIO 8 and 9 (uo[0],
/// uo[1]). Records the pair at every clock; host in quad mode.
pub(crate) fn transmitter(h: &mut Harness<'_>) -> Rc<RefCell<Vec<u8>>> {
    let tx = ethernet::tx();
    h.load_into(0b0001, &tx);
    h.configure(
        0,
        &tx,
        SmSetup {
            clkdiv: 0,
            pins: Pins {
                out_base: 8,
                set_base: 8,
                ..Pins::default()
            },
        },
    );
    h.set_quad(true);
    let pair = Rc::new(RefCell::new(Vec::new()));
    let sink = pair.clone();
    h.set_monitor(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 3)
    });
    pair
}

/// Receiver on state machine 1, reading GPIO 12 (ui[7], clear of the quad
/// lanes).
pub(crate) fn receiver(h: &mut Harness<'_>) {
    let rx = ethernet::rx(1, 0);
    h.load_into(0b0010, &rx);
    h.configure(
        1,
        &rx,
        SmSetup {
            clkdiv: 0,
            pins: Pins {
                in_base: 12,
                ..Pins::default()
            },
        },
    );
}

/// Drives the receiver input from `level(cycle)`.
pub(crate) fn drive_line<'a>(h: &mut Harness<'a>, mut level: impl FnMut(&Chip<'a>, u64) -> bool + 'a) {
    h.set_external(move |chip, cycle| {
        let bit = level(chip, cycle);
        chip.ui_in = (chip.ui_in & 0x7F) | u8::from(bit) << 7;
    });
}

/// Queues a frame for the transmitter and keeps its FIFO ahead of the
/// line: the first 8 words at once, then bursts of 4 as words leave.
pub(crate) fn send(h: &mut Harness<'_>, pair: &Rc<RefCell<Vec<u8>>>, frame: &[u8]) {
    let data = words(frame);
    let start = pair.borrow().len();
    let mut queue = vec![8 * frame.len() as u32 - 1];
    queue.extend(&data[..data.len().min(7)]);
    h.write_burst(Reg::txf(0), &queue);
    let mut next = data.len().min(7);
    // The first data bit goes out 64 bits after the line leaves idle.
    let mut first_bit = None;
    while next < data.len() {
        let samples = pair.borrow();
        if first_bit.is_none() {
            first_bit = samples[start..]
                .iter()
                .position(|&s| s != 0)
                .map(|i| (start + i) as u64 + 128 * HALF as u64);
        }
        let now = samples.len() as u64;
        drop(samples);
        let pulled = match first_bit {
            Some(at) if now >= at + 16 => ((now - at - 16) / WORD + 1) as usize,
            _ => 0,
        };
        let free = 8 - (next - pulled);
        let burst = 4.min(data.len() - next);
        if free >= burst {
            h.write_burst(Reg::txf(0), &data[next..next + burst]);
            next += burst;
        } else {
            h.ticks(16);
        }
    }
}

/// Reads one frame from the receiver as a host would: bursts of 4 words
/// while it arrives (by the clock, one word behind what a transmitter at
/// the nominal rate has sent: a slower one is allowed), then, once its IRQ
/// flag is up, single words until the count word, the word `n` at index
/// `(n + 1) / 32 + 1`. Returns the frame and frame check sequence bytes,
/// and the count word.
pub(crate) fn receive(h: &mut Harness<'_>, first_bit_at: Option<u64>) -> (Vec<u8>, u32) {
    let mut got = Vec::new();
    while h.read(Reg::IRQ) & 1 == 0 {
        let ready = match first_bit_at {
            Some(at) if h.cycle() >= at + WORD + 16 => ((h.cycle() - at - 16) / WORD) as usize,
            _ => 0,
        };
        if ready >= got.len() + 5 {
            got.extend(h.read_burst(Reg::rxf(1), 4));
        } else {
            h.ticks(64);
        }
    }
    let is_count = |got: &[u32]| {
        got.last()
            .is_some_and(|&n| (n as usize + 1) / 32 + 1 == got.len() - 1)
    };
    while !is_count(&got) {
        assert!(got.len() < 400, "no count word");
        got.push(h.read(Reg::rxf(1)));
    }
    h.write(Reg::IRQ, 1);
    assert_eq!(
        h.read(Reg::FDEBUG) & 0b1111,
        0,
        "the host never read an empty FIFO"
    );
    let count = got.pop().unwrap();
    let total = count as usize + 1;
    let mut bits = Vec::new();
    for (index, &word) in got.iter().enumerate() {
        let (from, to) = if index + 1 == got.len() {
            (32 - total % 32, 32)
        } else {
            (0, 32)
        };
        bits.extend((from..to).map(|i| word >> i & 1 == 1));
    }
    let bytes = bits[..total / 8 * 8]
        .chunks(8)
        .map(|b| b.iter().rev().fold(0u8, |a, &x| a << 1 | u8::from(x)))
        .collect();
    (bytes, count)
}

pub(crate) fn with_fcs(frame: &[u8]) -> Vec<u8> {
    line_bits(frame)
        .chunks(8)
        .map(|b| b.iter().rev().fold(0u8, |a, &x| a << 1 | u8::from(x)))
        .collect()
}

/// A generated line: idle, a link pulse, then frames (preamble from bit
/// `skip`, frame, frame check sequence, end of transmission, gap). With
/// `stretch`, every that many half bits lasts one clock longer (or shorter
/// with a negative value), a transmitter clock off by about 1 / (3 * stretch).
pub(crate) fn line(frames: &[Vec<u8>], skip: usize, stretch: i64) -> (Vec<bool>, Vec<u64>) {
    line_with_gaps(frames, skip, stretch, 400, 600)
}

/// [`line`] with `lead` idle clocks before the link pulse and `gap` idle
/// clocks after each frame.
pub(crate) fn line_with_gaps(
    frames: &[Vec<u8>],
    skip: usize,
    stretch: i64,
    lead: usize,
    gap: usize,
) -> (Vec<bool>, Vec<u64>) {
    let mut line = vec![false; lead];
    line.extend([true; 6]);
    line.extend([false; 1200]);
    let mut data_starts = Vec::new();
    let mut halves = 0i64;
    for frame in frames {
        let preamble = &preamble()[skip..];
        for (index, level) in ManchesterCode.encode(&[preamble, &line_bits(frame)].concat())
            .into_iter()
            .enumerate()
        {
            if index == 2 * preamble.len() {
                data_starts.push(line.len() as u64);
            }
            halves += 1;
            let clocks = match stretch {
                0 => HALF,
                s if halves % s.abs() == 0 => (HALF as i64 + s.signum()) as usize,
                _ => HALF,
            };
            line.extend(std::iter::repeat_n(level, clocks));
        }
        line.extend([true; 18]); // 300 ns
        line.extend(std::iter::repeat_n(false, gap));
    }
    line.extend([false; 2000]);
    (line, data_starts)
}
