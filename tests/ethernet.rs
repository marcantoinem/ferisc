//! 10BASE-T programs of `ferisc::programs::ethernet` on the whole chip at
//! 60 MHz: the transmitter's line against the 802.3 encoding, the receiver
//! on a generated line, and the two wired together.

use ferisc::config::Pins;
use ferisc::programs::ethernet;
use ferisc_test::Chip;
use ferisc_test::coder::{CRC32_POLY, crc_wide, lsb_first, manchester_encode, msb_first};
use ferisc_test::harness::{Harness, SmSetup, SpiTiming, reg};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Clocks per half bit at 60 MHz.
const HALF: usize = 3;
/// Clocks per FIFO word on the line.
const WORD: u64 = 32 * 2 * HALF as u64;

const HIGH: u8 = 0b01;
const LOW: u8 = 0b10;

/// A frame from the destination address to the end of the payload.
fn frame(seed: u8, len: usize) -> Vec<u8> {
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
fn line_bits(frame: &[u8]) -> Vec<bool> {
    let bits = lsb_first(frame);
    let fcs = !crc_wide(32, CRC32_POLY, 0xFFFF_FFFF, &bits);
    [bits, msb_first(fcs, 32)].concat()
}

fn preamble() -> Vec<bool> {
    lsb_first(&[0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0xD5])
}

/// FIFO words of a frame: little-endian bytes.
fn words(bytes: &[u8]) -> Vec<u32> {
    bytes
        .chunks(4)
        .map(|c| c.iter().rev().fold(0, |w, &b| w << 8 | u32::from(b)))
        .collect()
}

fn new_chip() -> Result<Harness<'static>, Box<dyn std::error::Error>> {
    let runtime = Box::leak(Box::new(SpadeRuntime::new(SpadeRuntimeOptions::default())?));
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    Ok(Harness::new(chip))
}

/// Transmitter on state machine 0: TD+ and TD- on GPIO 8 and 9 (uo[0],
/// uo[1]). Records the pair at every clock; host in quad mode.
fn transmitter(h: &mut Harness<'_>) -> Rc<RefCell<Vec<u8>>> {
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
    h.monitor = Some(Box::new(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 3)
    }));
    pair
}

/// Receiver on state machine 1, reading GPIO 12 (ui[7], clear of the quad
/// lanes).
fn receiver(h: &mut Harness<'_>) {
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
fn drive_line<'a>(h: &mut Harness<'a>, mut level: impl FnMut(&Chip<'a>, u64) -> bool + 'a) {
    h.external = Some(Box::new(move |chip, cycle| {
        let bit = level(chip, cycle);
        chip.ui_in = (chip.ui_in & 0x7F) | u8::from(bit) << 7;
    }));
}

/// Queues a frame for the transmitter and keeps its FIFO ahead of the
/// line: the first 8 words at once, then bursts of 4 as words leave.
fn send(h: &mut Harness<'_>, pair: &Rc<RefCell<Vec<u8>>>, frame: &[u8]) {
    let data = words(frame);
    let start = pair.borrow().len();
    let mut queue = vec![8 * frame.len() as u32 - 1];
    queue.extend(&data[..data.len().min(7)]);
    h.write_burst(reg::txf(0), &queue);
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
            h.write_burst(reg::txf(0), &data[next..next + burst]);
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
fn receive(h: &mut Harness<'_>, first_bit_at: Option<u64>) -> (Vec<u8>, u32) {
    let mut got = Vec::new();
    while h.read(reg::IRQ) & 1 == 0 {
        let ready = match first_bit_at {
            Some(at) if h.cycle >= at + WORD + 16 => ((h.cycle - at - 16) / WORD) as usize,
            _ => 0,
        };
        if ready >= got.len() + 5 {
            got.extend(h.read_burst(reg::rxf(1), 4));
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
        got.push(h.read(reg::rxf(1)));
    }
    h.write(reg::IRQ, 1);
    assert_eq!(
        h.read(reg::FDEBUG) & 0b1111,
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

fn with_fcs(frame: &[u8]) -> Vec<u8> {
    line_bits(frame)
        .chunks(8)
        .map(|b| b.iter().rev().fold(0u8, |a, &x| a << 1 | u8::from(x)))
        .collect()
}

#[test]
fn tx_line_follows_802_3() -> TestResult {
    let mut h = new_chip()?;
    let pair = transmitter(&mut h);
    h.enable(0b0001);
    h.ticks(100);
    for (seed, len) in [(1u8, 60usize), (2, 64)] {
        let frame = frame(seed, len);
        let start = pair.borrow().len();
        send(&mut h, &pair, &frame);
        let bits = [preamble(), line_bits(&frame)].concat();
        h.ticks(bits.len() * 2 * HALF + 1200);
        let samples = pair.borrow();
        let first = start
            + samples[start..]
                .iter()
                .position(|&s| s != 0)
                .expect("a frame");
        for (index, &level) in manchester_encode(&bits).iter().enumerate() {
            let at = first + index * HALF;
            let want = if level { HIGH } else { LOW };
            assert!(
                samples[at..at + HALF].iter().all(|&s| s == want),
                "frame {seed}: half bit {index} should be {want:02b} for {HALF} clocks, got {:?}",
                &samples[at..at + HALF]
            );
        }
        // End of transmission: positive for 16 clocks (267 ns after the last
        // bit), then idle through the interframe gap.
        let end = first + bits.len() * 2 * HALF;
        assert!(
            samples[end..end + 16].iter().all(|&s| s == HIGH),
            "frame {seed}: end of transmission"
        );
        assert!(
            samples[end + 16..end + 16 + 576].iter().all(|&s| s == 0),
            "frame {seed}: idle after the frame"
        );
    }
    Ok(())
}

#[test]
fn tx_link_pulses() -> TestResult {
    let mut h = new_chip()?;
    let pair = transmitter(&mut h);
    h.enable(0b0001);
    h.ticks(2_000_000);
    let samples = pair.borrow();
    let rises: Vec<usize> = samples
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w[0] == 0 && w[1] != 0)
        .map(|(i, _)| i + 1)
        .collect();
    assert_eq!(rises.len(), 2, "two link pulses in 33 ms");
    for &at in &rises {
        assert!(
            samples[at..at + 6].iter().all(|&s| s == HIGH) && samples[at + 6] == 0,
            "a 100 ns positive pulse"
        );
    }
    // 802.3: 16 ms +- 8 ms apart.
    let period = (rises[1] - rises[0]) as f64 / 60e3;
    assert!(
        (8.0..=24.0).contains(&period),
        "link pulse period {period} ms"
    );
    Ok(())
}

/// A generated line: idle, a link pulse, then frames (preamble from bit
/// `skip`, frame, frame check sequence, end of transmission, gap). With
/// `stretch`, every that many half bits lasts one clock longer (or shorter
/// with a negative value), a transmitter clock off by about 1 / (3 * stretch).
fn line(frames: &[Vec<u8>], skip: usize, stretch: i64) -> (Vec<bool>, Vec<u64>) {
    line_with_gaps(frames, skip, stretch, 400, 600)
}

/// [`line`] with `lead` idle clocks before the link pulse and `gap` idle
/// clocks after each frame.
fn line_with_gaps(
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
        for (index, level) in manchester_encode(&[preamble, &line_bits(frame)].concat())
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

/// Receives `frames` from a generated line, reading the FIFO as it fills.
fn receive_line(frames: &[Vec<u8>], skip: usize, stretch: i64) -> TestResult {
    let (levels, data_starts) = line(frames, skip, stretch);
    let mut h = new_chip()?;
    receiver(&mut h);
    h.set_quad(true);
    let origin = Rc::new(RefCell::new(None::<u64>));
    let at = origin.clone();
    drive_line(&mut h, move |_, cycle| {
        let start = *at.borrow_mut().get_or_insert(cycle);
        levels
            .get((cycle - start) as usize)
            .copied()
            .unwrap_or(false)
    });
    h.enable(0b0010);
    let origin = origin.borrow().unwrap_or(h.cycle);
    for (index, frame) in frames.iter().enumerate() {
        let what = format!(
            "skip {skip}, stretch {stretch}, frame {index} ({} bytes)",
            frame.len()
        );
        let (bytes, count) = receive(&mut h, Some(origin + data_starts[index]));
        assert_eq!(count as usize, 8 * (frame.len() + 4), "{what}: count");
        assert_eq!(bytes, with_fcs(frame), "{what}");
        let residue = crc_wide(32, CRC32_POLY, 0xFFFF_FFFF, &lsb_first(&bytes));
        assert_eq!(residue, 0xC704_DD7B, "{what}: the host's FCS check");
    }
    Ok(())
}

#[test]
fn rx_receives_frames() -> TestResult {
    // A link pulse first, then two frames, the preamble whole or cut short.
    for skip in [0, 23] {
        receive_line(&[frame(3, 60), frame(4, 100)], skip, 0)?;
    }
    Ok(())
}

#[test]
fn rx_follows_the_transmitter_clock() -> TestResult {
    // One half bit in `stretch` a clock longer (a slower transmitter) or
    // shorter (a faster one): 1.7 % off, and 200 ppm over a longest frame,
    // the worst 802.3 allows between two stations.
    for stretch in [20, -20] {
        receive_line(&[frame(5, 60), frame(6, 100)], 5, stretch)?;
    }
    for stretch in [1600, -1600] {
        receive_line(&[frame(7, 1514)], 5, stretch)?;
    }
    Ok(())
}

#[test]
fn tx_to_rx() -> TestResult {
    let mut h = new_chip()?;
    let pair = transmitter(&mut h);
    receiver(&mut h);
    // The comparator reads 1 while TD+ is above TD-.
    drive_line(&mut h, |chip, _| chip.uo_out & 3 == HIGH);
    h.enable(0b0011);
    h.ticks(100);
    for seed in 5..8u8 {
        // Short frames, so that each fits the FIFOs at once.
        let frame = frame(seed, 20);
        send(&mut h, &pair, &frame);
        let (bytes, count) = receive(&mut h, None);
        assert_eq!(count as usize, 8 * (frame.len() + 4), "frame {seed}: count");
        assert_eq!(bytes, with_fcs(&frame), "frame {seed}");
    }
    assert_eq!(h.read(reg::IRQ), 0, "no flag left");
    Ok(())
}

/// Reads a USB packet of `len` bytes from `usb::rx` on state machine `sm`.
fn usb_packet(h: &mut Harness<'_>, sm: u8, len: usize) -> Vec<u8> {
    let read = |h: &mut Harness<'_>| {
        let mut tries = 0;
        while h.read(reg::FSTAT) >> (8 + sm) & 1 == 1 {
            h.ticks(200);
            tries += 1;
            assert!(tries < 10_000, "no USB packet");
        }
        h.read(reg::rxf(sm))
    };
    let bits = 8 * len;
    let mut words: Vec<u32> = (0..(bits + 2) / 32 + 1).map(|_| read(h)).collect();
    let n = read(h) as usize;
    assert!(n == bits + 1 || n == bits + 2, "{n} bits for {len} bytes");
    words.push(n as u32);
    ferisc::programs::usb::packet(&words)
}

/// Ethernet and USB at once, all four state machines busy: the 10BASE-T
/// transmitter (SM0) wired to the receiver (SM1), and a USB low-speed
/// device on SM2 and SM3, its line coders separate from Ethernet's, that
/// answers a host while frames go through.
#[test]
fn ethernet_and_usb_together() -> TestResult {
    use ferisc::programs::usb;
    use ferisc_test::usb_host::UsbHost;
    let mut h = new_chip()?;
    let pair = transmitter(&mut h);
    receiver(&mut h);
    // USB at 1.5 Mbit/s: 40 clocks per bit, 10 steps of 4 clocks. D- on
    // GPIO 0, D+ on GPIO 1.
    let (rx, link) = (usb::rx(10, 2), usb::half_duplex(10, 3, 2));
    h.load_into(0b0100, &rx);
    h.load_into(0b1000, &link);
    let pins = Pins {
        in_base: 0,
        out_base: 0,
        set_base: 0,
        ..Pins::default()
    };
    h.configure(2, &rx, SmSetup { clkdiv: 3, pins });
    h.configure(3, &link, SmSetup { clkdiv: 3, pins });
    let host = Rc::new(RefCell::new(UsbHost::new(40, 0)));
    let model = host.clone();
    // Clocks with both pairs busy.
    let both = Rc::new(RefCell::new(0usize));
    let count = both.clone();
    h.external = Some(Box::new(move |chip, _| {
        // The comparator reads 1 while TD+ is above TD-.
        let bit = chip.uo_out & 3 == HIGH;
        chip.ui_in = (chip.ui_in & 0x7F) | u8::from(bit) << 7;
        let mut usb = model.borrow_mut();
        let usb_busy = !usb.idle() || chip.uio_oe & 3 != 0;
        usb.clock(chip);
        if chip.uo_out & 3 != 0 && usb_busy {
            *count.borrow_mut() += 1;
        }
    }));
    h.enable(0b1111);
    h.ticks(100);

    for (device_packets, seed) in (0..3u8).enumerate() {
        // The host sends a data packet (4.3k clocks), and a frame goes out
        // at the same time (1.5k clocks; short, so that it fits the RX FIFO
        // until the host reads it).
        let payload: Vec<u8> = (0..8)
            .map(|i| seed.wrapping_mul(31).wrapping_add(i))
            .collect();
        let pid = if seed % 2 == 0 { 0xC3 } else { 0x4B };
        let data: Vec<u8> = [&[pid][..], &payload, &usb::crc16(&payload)].concat();
        host.borrow_mut().send(&data);
        let frame = frame(10 + seed, 20);
        send(&mut h, &pair, &frame);
        assert_eq!(
            usb_packet(&mut h, 2, data.len()),
            data,
            "round {seed}: the host's data packet"
        );
        // The device's ACK goes out while the host reads the frame.
        for word in usb::frame(&[0xD2]) {
            h.write(reg::txf(3), word);
        }
        let (bytes, count) = receive(&mut h, None);
        assert_eq!(
            count as usize,
            8 * (frame.len() + 4),
            "round {seed}: frame count"
        );
        assert_eq!(bytes, with_fcs(&frame), "round {seed}: frame");
        let mut tries = 0;
        while host.borrow().sent.len() == device_packets || h.chip.uio_oe & 0b11 != 0 {
            h.ticks(400);
            tries += 1;
            assert!(tries < 100, "round {seed}: no ACK");
        }
        let sent = host.borrow().decode(&host.borrow().sent[device_packets]);
        assert_eq!(sent, [0xD2], "round {seed}: the device's ACK");
        assert_eq!(
            usb_packet(&mut h, 2, 1),
            [0xD2],
            "round {seed}: the device's own ACK"
        );
    }
    let both = *both.borrow();
    assert!(both > 3 * 1000, "both pairs busy for {both} clocks only");
    assert_eq!(host.borrow().collisions, 0);
    assert_eq!(h.read(reg::IRQ), 0, "no flag left");
    Ok(())
}

/// One direction of the bridge as the host firmware sees it: a receiver
/// on one port and the transmitter of the other. The firmware has no FIFO
/// levels: it learns that a frame starts from `FSTAT`, then paces its reads
/// and writes by the clock, as a timer would.
struct Direction {
    rx_sm: u8,
    tx_sm: u8,
    frame_irq: u8,
    /// FIFO depths of the two state machines.
    rx_depth: usize,
    tx_depth: usize,
    /// Receiving: the clock by which the first word was there, the words.
    rx_start: Option<u64>,
    got: Vec<u32>,
    received: Vec<Vec<u8>>,
    /// Frames waiting for the transmitter, as FIFO words.
    out: std::collections::VecDeque<Vec<u32>>,
    /// Sending: the words of the frame, how many are written, the clock by
    /// which the first data bit has gone out for sure.
    sending: Option<(Vec<u32>, usize, u64)>,
    /// The transmitter takes a new frame from this clock on.
    tx_free_at: u64,
}

impl Direction {
    fn new(rx_sm: u8, tx_sm: u8, frame_irq: u8, rx_depth: usize, tx_depth: usize) -> Direction {
        Direction {
            rx_sm,
            tx_sm,
            frame_irq,
            rx_depth,
            tx_depth,
            rx_start: None,
            got: Vec::new(),
            received: Vec::new(),
            out: Default::default(),
            sending: None,
            tx_free_at: 0,
        }
    }

    /// Words the receiver has pushed at least: the first one by `rx_start`,
    /// then one per word time, never more than the FIFO holds.
    fn rx_ready(&self, now: u64) -> usize {
        let pushed = self
            .rx_start
            .map_or(0, |start| 1 + ((now - start) / WORD) as usize);
        pushed.min(self.got.len() + self.rx_depth)
    }

    /// One turn of the firmware for this direction.
    /// The receiving half of one turn of the firmware: `fstat` and `irq`
    /// were read together at clock `polled`.
    fn serve_rx(
        &mut self,
        h: &mut Harness<'_>,
        (fstat, irq, polled): (u32, u32, u64),
        forward: &mut Vec<Vec<u32>>,
    ) {
        let now = polled;
        let rx_empty = fstat >> (8 + self.rx_sm) & 1 == 1;
        let rx_full = fstat & 1 << self.rx_sm != 0;
        if self.rx_start.is_none() && !rx_empty {
            self.rx_start = Some(now);
        }
        if self.rx_start.is_some() {
            let ended = irq >> self.frame_irq & 1 == 1;
            // Words there for sure: all of them when the FIFO is full, one
            // when it is not empty, and while the frame lasts, those the
            // clock says were pushed by the poll (the frame had not ended
            // then), less one for the time the start took to be seen.
            let mut ready = if rx_full {
                self.rx_depth
            } else {
                usize::from(!rx_empty)
            };
            if !ended {
                ready = ready.max(self.rx_ready(polled).saturating_sub(self.got.len() + 1));
            }
            if !ended && ready >= 2.min(self.rx_depth / 2) {
                let burst = h.read_burst(reg::rxf(self.rx_sm), ready.min(self.rx_depth));
                self.got.extend(burst);
            } else if ended {
                // The frame has ended: the rest, up to the count word, two
                // words a turn so that the transmitters keep their pace.
                let is_count = |got: &[u32]| {
                    got.last()
                        .is_some_and(|&n| (n as usize + 1) / 32 + 1 == got.len() - 1)
                };
                for _ in 0..2 {
                    if is_count(&self.got) {
                        break;
                    }
                    self.got.push(h.read(reg::rxf(self.rx_sm)));
                    assert!(
                        self.got.len() < 400,
                        "SM{}: no count word, FDEBUG {:08x}, cycle {}",
                        self.rx_sm,
                        h.read(reg::FDEBUG),
                        h.cycle
                    );
                }
                if !is_count(&self.got) {
                    return;
                }
                h.write(reg::IRQ, 1 << self.frame_irq);
                let count = self.got.pop().unwrap() as usize + 1;
                let mut bits = Vec::new();
                for (i, &word) in self.got.iter().enumerate() {
                    let (lo, hi) = if i + 1 == self.got.len() {
                        (32 - count % 32, 32)
                    } else {
                        (0, 32)
                    };
                    bits.extend((lo..hi).map(|b| word >> b & 1 == 1));
                }
                let bytes: Vec<u8> = bits[..count / 8 * 8]
                    .chunks(8)
                    .map(|b| b.iter().rev().fold(0u8, |a, &x| a << 1 | u8::from(x)))
                    .collect();
                // The firmware checks the FCS and forwards the frame without it.
                let fcs_ok =
                    crc_wide(32, CRC32_POLY, 0xFFFF_FFFF, &lsb_first(&bytes)) == 0xC704_DD7B;
                assert!(
                    fcs_ok,
                    "SM{}: FCS of a {}-byte frame, FDEBUG {:08x}",
                    self.rx_sm,
                    bytes.len(),
                    h.read(reg::FDEBUG)
                );
                let frame = bytes[..bytes.len() - 4].to_vec();
                let mut queue = vec![8 * frame.len() as u32 - 1];
                queue.extend(words(&frame));
                forward.push(queue);
                self.received.push(frame);
                self.rx_start = None;
                self.got.clear();
            }
        }
    }

    /// The transmitting half of one turn of the firmware.
    fn serve_tx(&mut self, h: &mut Harness<'_>) {
        let now = h.cycle;
        match self.sending.take() {
            None if now >= self.tx_free_at => {
                if let Some(queue) = self.out.pop_front() {
                    let first = queue.len().min(4);
                    h.write_burst(reg::txf(self.tx_sm), &queue[..first]);
                    // The count word was in by the end of its own SPI word
                    // (chip select, command byte, one quad word: 34 SCK
                    // half periods, each `spi.half` half clocks); the transmitter takes it within one
                    // idle-loop turn (34 steps), then sends the preamble
                    // (64 bits).
                    let spi = 17 * h.spi.half as u64 + 8;
                    let first_bit = now + spi + 34 + 64 * 2 * HALF as u64 + 16;
                    let bits = 8 * (queue.len() as u64 - 1) * 4 + 32;
                    // FCS, end of transmission, the gap loop.
                    self.tx_free_at = first_bit + bits * 2 * HALF as u64 + 16 + 18 * 32 + 64;
                    self.sending = Some((queue, first, first_bit));
                }
            }
            None => {}
            Some((queue, written, first_bit)) => {
                // Data words taken: one as each word's first bit goes out.
                let taken = 1 + if now >= first_bit {
                    ((now - first_bit) / WORD) as usize + 1
                } else {
                    0
                };
                let free = self.tx_depth - (written - taken.min(written));
                let burst = free.min(queue.len() - written).min(4);
                let written = if burst >= 2 || (burst > 0 && written + burst == queue.len()) {
                    h.write_burst(reg::txf(self.tx_sm), &queue[written..written + burst]);
                    written + burst
                } else {
                    written
                };
                if written < queue.len() {
                    self.sending = Some((queue, written, first_bit));
                }
            }
        }
    }
}

/// A two-port 10BASE-T bridge on the four state machines: the host, in
/// quad mode, checks the FCS of each frame one port receives and queues
/// the frame on the other port's transmitter, which adds a new FCS. Four
/// line coders at work, the receivers following each partner's clock.
///
/// Port A: receiver SM0 (GPIO 12), transmitter SM2 (GPIO 8 and 9). Port
/// B: receiver SM1 (GPIO 11), transmitter SM3 (GPIO 10 and 11). The
/// receivers get the 8-word FIFOs, since frames come when the partner
/// sends them; the host feeds the transmitters at its own pace. The host
/// link sets the limit: a receiver and a transmitter at full rate together
/// need 20 Mbit/s plus the SPI commands, the dummy cycles of the reads and
/// the status polls. SCK at the speed of the system clock carries that
/// with room to spare; SCK at clk / 8 (30 Mbit/s raw in quad mode) does
/// not.
#[test]
fn two_port_bridge() -> TestResult {
    // SCK at the speed of the system clock (240 Mbit/s in quad mode):
    // frames 600 clocks apart, just over the 9.6 us gap of 802.3, so both
    // lines run at full rate.
    bridge(1, 600)?;
    // SCK at clk / 8 (30 Mbit/s): frames 5,000 clocks apart, about 60 % of
    // the line (3,000 apart fails).
    bridge(8, 5_000)
}

/// Runs the bridge with the host's SCK half period `spi_half` (in half
/// system clocks) and `gap`
/// idle clocks after each frame.
fn bridge(spi_half: usize, gap: usize) -> TestResult {
    let mut h = new_chip()?;
    h.spi = SpiTiming {
        half: spi_half,
        offset: 0,
    };
    let tx = ethernet::tx();
    h.load_into(0b1100, &tx);
    h.configure(
        2,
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
    h.configure(
        3,
        &tx,
        SmSetup {
            clkdiv: 0,
            pins: Pins {
                out_base: 10,
                set_base: 10,
                ..Pins::default()
            },
        },
    );
    let (rx_a, rx_b) = (ethernet::rx(0, 0), ethernet::rx(1, 1));
    h.load_into(0b0001, &rx_a);
    h.load_into(0b0010, &rx_b);
    h.configure(
        0,
        &rx_a,
        SmSetup {
            clkdiv: 0,
            pins: Pins {
                in_base: 12,
                ..Pins::default()
            },
        },
    );
    h.configure(
        1,
        &rx_b,
        SmSetup {
            clkdiv: 0,
            pins: Pins {
                in_base: 11,
                ..Pins::default()
            },
        },
    );
    h.set_quad(true);

    // Port A's partner sends three frames, then port B's partner, its clock
    // 0.5 % slow, sends two frames back.
    let from_a = vec![frame(21, 100), frame(22, 64), frame(23, 300)];
    let from_b = vec![frame(31, 80), frame(32, 200)];
    let (line_a, _) = line_with_gaps(&from_a, 0, 0, 400, gap);
    // Port B's frames come once port A's last one has gone out on port B.
    let (line_b, _) = line_with_gaps(&from_b, 0, 66, line_a.len() + 16_000, gap);
    let sent: Rc<RefCell<[Vec<u8>; 2]>> = Rc::new(RefCell::new([Vec::new(), Vec::new()]));
    let sink = sent.clone();
    let origin = Rc::new(RefCell::new(None::<u64>));
    h.external = Some(Box::new(move |chip, cycle| {
        let start = *origin.borrow_mut().get_or_insert(cycle);
        let t = (cycle - start) as usize;
        let a = line_a.get(t).copied().unwrap_or(false);
        let b = line_b.get(t).copied().unwrap_or(false);
        chip.ui_in = (chip.ui_in & 0x3F) | u8::from(a) << 7 | u8::from(b) << 6;
        let mut sent = sink.borrow_mut();
        sent[0].push(chip.uo_out & 3);
        sent[1].push(chip.uo_out >> 2 & 3);
    }));
    h.enable(0b1111);

    // A to B, B to A.
    let mut ways = [Direction::new(0, 3, 0, 8, 4), Direction::new(1, 2, 1, 8, 4)];
    let total = from_a.len() + from_b.len();
    let limit = h.cycle + 400_000;
    loop {
        let done = ways.iter().map(|w| w.received.len()).sum::<usize>() == total;
        if done && ways.iter().all(|w| w.sending.is_none() && w.out.is_empty()) {
            break;
        }
        assert!(h.cycle < limit, "the bridge stalled");
        // FSTAT and IRQ in one transaction: a burst on registers other
        // than the FIFOs moves to the next address.
        let polled = h.cycle;
        let status = h.read_burst(reg::FSTAT, 2);
        // The transmitters first: their FIFOs are the shallow ones.
        for way in ways.iter_mut() {
            way.serve_tx(&mut h);
        }
        for way in ways.iter_mut() {
            let mut forward = Vec::new();
            way.serve_rx(&mut h, (status[0], status[1], polled), &mut forward);
            way.out.extend(forward);
        }
    }
    h.ticks(20_000);
    let fdebug = h.read(reg::FDEBUG);
    assert_eq!(ways[0].received, from_a, "port A received");
    assert_eq!(ways[1].received, from_b, "port B received");
    // Each port sent what the other received, with a fresh FCS: port A's
    // pair is GPIO 8 and 9, port B's GPIO 10 and 11.
    let sent = sent.borrow();
    for (index, frames) in [(0, &from_b), (1, &from_a)] {
        let samples = &sent[index];
        let mut cursor = 0;
        for (n, frame) in frames.iter().enumerate() {
            let first = cursor
                + samples[cursor..]
                    .iter()
                    .position(|&s| s == LOW)
                    .expect("a frame");
            let bits = [preamble(), line_bits(frame)].concat();
            for (i, &level) in manchester_encode(&bits).iter().enumerate() {
                let at = first + i * HALF;
                let want = if level { HIGH } else { LOW };
                assert!(
                    samples[at..at + HALF].iter().all(|&s| s == want),
                    "port {index}, frame {n}: half bit {i}, FDEBUG {fdebug:08x}"
                );
            }
            cursor = first + bits.len() * 2 * HALF;
        }
    }
    assert_eq!(fdebug, 0, "no FIFO overrun or underrun");
    Ok(())
}

// Outside judge: Wireshark's dissectors (`tshark`, in `nix develop .#sim`)
// read the frames the chip sent and received. They check the Ethernet frame
// check sequence, which the chip's line coder computes, and the IPv4 and
// UDP checksums of the frames' contents.

/// An Ethernet II frame carrying an IPv4 UDP datagram of `payload` bytes,
/// padded to the 60-byte minimum, without its FCS.
fn ip_frame(seed: u8, payload: usize) -> Vec<u8> {
    let mut data = frame(seed, payload + 14)[14..].to_vec();
    data.truncate(payload);
    let (src, dst) = ([192u8, 168, 7, 10], [192u8, 168, 7, 20 + seed]);
    let udp_len = (8 + payload) as u16;
    let mut udp = [5000u16.to_be_bytes(), 6000u16.to_be_bytes(), udp_len.to_be_bytes(), [0, 0]].concat();
    udp.extend(&data);
    let sum = |bytes: &[u8], init: u32| {
        let mut s = bytes.chunks(2).fold(init, |s, c| s + (u32::from(c[0]) << 8 | u32::from(*c.get(1).unwrap_or(&0))));
        while s > 0xFFFF {
            s = (s & 0xFFFF) + (s >> 16);
        }
        !(s as u16)
    };
    let pseudo = [&src[..], &dst[..], &[0, 17], &udp_len.to_be_bytes()[..]].concat();
    let udp_sum = sum(&udp, u32::from(!sum(&pseudo, 0)));
    udp[6..8].copy_from_slice(&udp_sum.to_be_bytes());
    let total = (20 + udp.len()) as u16;
    let mut ip = vec![0x45, 0, total.to_be_bytes()[0], total.to_be_bytes()[1], 0x12, seed, 0x40, 0, 64, 17, 0, 0];
    ip.extend(src);
    ip.extend(dst);
    let ip_sum = sum(&ip, 0);
    ip[10..12].copy_from_slice(&ip_sum.to_be_bytes());
    let mut bytes = vec![0x02, 0x00, 0x5E, 0x10, 0x00, 0x20 + seed];
    bytes.extend([0x02, 0x00, 0x5E, 0x10, 0x00, seed]);
    bytes.extend([0x08, 0x00]);
    bytes.extend(ip);
    bytes.extend(udp);
    bytes.resize(bytes.len().max(60), 0);
    bytes
}

/// Writes `frames` (with their FCS) to a pcap file and returns one line of
/// tshark's fields per frame: destination, source, EtherType, FCS status,
/// IPv4 and UDP checksum status, UDP payload.
fn tshark(name: &str, frames: &[Vec<u8>]) -> Vec<String> {
    let mut pcap = Vec::new();
    for w in [0xA1B2_C3D4u32] {
        pcap.extend(w.to_le_bytes());
    }
    pcap.extend(2u16.to_le_bytes());
    pcap.extend(4u16.to_le_bytes());
    pcap.extend([0u8; 8]);
    pcap.extend(65535u32.to_le_bytes());
    pcap.extend(1u32.to_le_bytes()); // LINKTYPE_ETHERNET
    for (i, f) in frames.iter().enumerate() {
        pcap.extend((i as u32).to_le_bytes());
        pcap.extend(0u32.to_le_bytes());
        pcap.extend((f.len() as u32).to_le_bytes());
        pcap.extend((f.len() as u32).to_le_bytes());
        pcap.extend(f);
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("tshark");
    std::fs::create_dir_all(&dir).expect("pcap directory");
    let file = dir.join(format!("{name}.pcap"));
    std::fs::write(&file, pcap).expect("pcap file");
    let out = std::process::Command::new("tshark")
        .arg("-r")
        .arg(&file)
        .args(["-o", "eth.fcs:Always", "-o", "eth.check_fcs:TRUE", "-o", "ip.check_checksum:TRUE", "-o", "udp.check_checksum:TRUE"])
        .args(["-T", "fields", "-E", "separator=,"])
        .args(["-e", "eth.dst", "-e", "eth.src", "-e", "eth.type", "-e", "eth.fcs.status", "-e", "ip.checksum.status", "-e", "udp.checksum.status", "-e", "data.data"])
        .output()
        .expect("tshark: run the tests in `nix develop .#sim`");
    assert!(out.status.success(), "tshark: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("UTF-8").lines().map(String::from).collect()
}

/// What tshark should say of a good frame from [`ip_frame`].
fn tshark_good(frame: &[u8]) -> String {
    let mac = |m: &[u8]| m.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(":");
    let payload_len = usize::from(u16::from_be_bytes([frame[38], frame[39]])) - 8;
    let payload: String = frame[42..42 + payload_len].iter().map(|b| format!("{b:02x}")).collect();
    format!("{},{},0x0800,{GOOD},{GOOD},{GOOD},{payload}", mac(&frame[..6]), mac(&frame[6..12]))
}

/// tshark's values for a checksum it verified and found good or bad
/// (`PROTO_CHECKSUM_E_GOOD`, `_BAD`).
const GOOD: &str = "1";
const BAD: &str = "0";

/// Decodes the transmitter's pair as a receiver would, from the 802.3 rules
/// alone: half bits of `HALF` clocks from the first one off idle, a bit
/// being the level of its second half (TD+ high: 1), up to the end of
/// transmission; then the bytes after the start frame delimiter, least
/// significant bit first.
fn decode_pair(samples: &[u8]) -> Vec<u8> {
    let first = samples.iter().position(|&s| s != 0).expect("a frame");
    let half = |k: usize| samples.get(first + k * HALF + HALF / 2).copied().unwrap_or(0);
    let mut bits = Vec::new();
    for k in 0.. {
        let (a, b) = (half(2 * k), half(2 * k + 1));
        if a == 0 || b == 0 || a == b {
            break;
        }
        bits.push(b == HIGH);
    }
    let sfd = bits.windows(2).position(|w| w[0] && w[1]).expect("start frame delimiter") + 2;
    bits[sfd..].chunks_exact(8).map(|c| c.iter().rev().fold(0u8, |a, &x| a << 1 | u8::from(x))).collect()
}

#[test]
fn tshark_reads_sent_and_received_frames() -> TestResult {
    let frames: Vec<Vec<u8>> = [(1u8, 18usize), (2, 100), (3, 400), (4, 1472)].iter().map(|&(s, n)| ip_frame(s, n)).collect();
    // Sent: the transmitter's line, decoded by the rules of 802.3.
    let mut sent = Vec::new();
    {
        let mut h = new_chip()?;
        let pair = transmitter(&mut h);
        h.enable(0b0001);
        h.ticks(100);
        for f in &frames {
            let start = pair.borrow().len();
            send(&mut h, &pair, f);
            h.ticks((64 + 8 * (f.len() + 4)) * 2 * HALF + 1200);
            sent.push(decode_pair(&pair.borrow()[start..]));
        }
    }
    let got = tshark("ethernet_tx", &sent);
    assert_eq!(got, frames.iter().map(|f| tshark_good(f)).collect::<Vec<_>>());
    // The judge is not blind: one bit off in a frame, and its FCS (and the
    // UDP checksum) are bad.
    let mut broken = sent[1].clone();
    broken[50] ^= 0x10;
    let verdict = tshark("ethernet_tx_broken", &[broken]);
    let fields: Vec<&str> = verdict[0].split(',').collect();
    assert_eq!((fields[3], fields[5]), (BAD, BAD), "{verdict:?}");
    // Received: what the receiver hands the host, from a line it decodes.
    let (levels, data_starts) = line(&frames, 0, 0);
    let mut h = new_chip()?;
    receiver(&mut h);
    h.set_quad(true);
    let origin = Rc::new(RefCell::new(None::<u64>));
    let at = origin.clone();
    drive_line(&mut h, move |_, cycle| {
        let start = *at.borrow_mut().get_or_insert(cycle);
        levels.get((cycle - start) as usize).copied().unwrap_or(false)
    });
    h.enable(0b0010);
    let origin = origin.borrow().unwrap_or(h.cycle);
    let received: Vec<Vec<u8>> = (0..frames.len()).map(|i| receive(&mut h, Some(origin + data_starts[i])).0).collect();
    let got = tshark("ethernet_rx", &received);
    assert_eq!(got, frames.iter().map(|f| tshark_good(f)).collect::<Vec<_>>());
    Ok(())
}
