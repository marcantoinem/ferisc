//! 10BASE-T programs of `ferisc::programs::ethernet` on the whole chip at
//! 60 MHz: the transmitter's line against the 802.3 encoding, the receiver
//! on a generated line, and the two wired together.

use ferisc::config::Pins;
use ferisc::programs::ethernet;
use ferisc_test::Chip;
use ferisc_test::coder::{CRC32_POLY, crc_wide, lsb_first, manchester_encode, msb_first};
use ferisc_test::harness::{Harness, SmSetup, reg};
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
    bytes.chunks(4).map(|c| c.iter().rev().fold(0, |w, &b| w << 8 | u32::from(b))).collect()
}

fn new_chip() -> Result<Harness<'static>, Box<dyn std::error::Error>> {
    let runtime = Box::leak(Box::new(SpadeRuntime::new(SpadeRuntimeOptions::default())?));
    let chip = runtime.create_model::<Chip>(&SpadeModelConfig::default())?;
    Ok(Harness::new(chip))
}

/// Transmitter on state machine 0: TD+ and TD- on GPIO 8 and 9 (uo[0],
/// uo[1]). Records the pair at every clock; host in quad mode.
fn transmitter(h: &mut Harness<'_>) -> Rc<RefCell<Vec<u8>>> {
    let tx = ethernet::tx();
    h.load_into(0b0001, &tx);
    h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
    h.set_quad(true);
    let pair = Rc::new(RefCell::new(Vec::new()));
    let sink = pair.clone();
    h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push(chip.uo_out & 3)));
    pair
}

/// Receiver on state machine 1, reading GPIO 12 (ui[7], clear of the quad
/// lanes).
fn receiver(h: &mut Harness<'_>) {
    let rx = ethernet::rx(1, 0);
    h.load_into(0b0010, &rx);
    h.configure(1, &rx, SmSetup { clkdiv: 0, pins: Pins { in_base: 12, ..Pins::default() } });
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
            first_bit = samples[start..].iter().position(|&s| s != 0).map(|i| (start + i) as u64 + 128 * HALF as u64);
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
/// while it arrives (by the clock), then, once its IRQ flag is up, single
/// words until the count word, the word `n` at index `(n + 1) / 32 + 1`.
/// Returns the frame and frame check sequence bytes, and the count word.
fn receive(h: &mut Harness<'_>, first_bit_at: Option<u64>) -> (Vec<u8>, u32) {
    let mut got = Vec::new();
    while h.read(reg::IRQ) & 1 == 0 {
        let ready = match first_bit_at {
            Some(at) if h.cycle >= at + WORD + 16 => ((h.cycle - at - 16) / WORD) as usize,
            _ => 0,
        };
        if ready >= got.len() + 4 {
            got.extend(h.read_burst(reg::rxf(1), 4));
        } else {
            h.ticks(64);
        }
    }
    let is_count = |got: &[u32]| got.last().is_some_and(|&n| (n as usize + 1) / 32 + 1 == got.len() - 1);
    while !is_count(&got) {
        assert!(got.len() < 400, "no count word");
        got.push(h.read(reg::rxf(1)));
    }
    h.write(reg::IRQ, 1);
    let count = got.pop().unwrap();
    let total = count as usize + 1;
    let mut bits = Vec::new();
    for (index, &word) in got.iter().enumerate() {
        let (from, to) = if index + 1 == got.len() { (32 - total % 32, 32) } else { (0, 32) };
        bits.extend((from..to).map(|i| word >> i & 1 == 1));
    }
    let bytes = bits[..total / 8 * 8].chunks(8).map(|b| b.iter().rev().fold(0u8, |a, &x| a << 1 | u8::from(x))).collect();
    (bytes, count)
}

fn with_fcs(frame: &[u8]) -> Vec<u8> {
    line_bits(frame).chunks(8).map(|b| b.iter().rev().fold(0u8, |a, &x| a << 1 | u8::from(x))).collect()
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
        let first = start + samples[start..].iter().position(|&s| s != 0).expect("a frame");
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
        assert!(samples[end..end + 16].iter().all(|&s| s == HIGH), "frame {seed}: end of transmission");
        assert!(samples[end + 16..end + 16 + 576].iter().all(|&s| s == 0), "frame {seed}: idle after the frame");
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
    let rises: Vec<usize> = samples.windows(2).enumerate().filter(|(_, w)| w[0] == 0 && w[1] != 0).map(|(i, _)| i + 1).collect();
    assert_eq!(rises.len(), 2, "two link pulses in 33 ms");
    for &at in &rises {
        assert!(samples[at..at + 6].iter().all(|&s| s == HIGH) && samples[at + 6] == 0, "a 100 ns positive pulse");
    }
    // 802.3: 16 ms +- 8 ms apart.
    let period = (rises[1] - rises[0]) as f64 / 60e3;
    assert!((8.0..=24.0).contains(&period), "link pulse period {period} ms");
    Ok(())
}

/// A generated line: idle, a link pulse, then frames (preamble from bit
/// `skip`, frame, frame check sequence, end of transmission, gap). With
/// `stretch`, every that many half bits lasts one clock longer (or shorter
/// with a negative value), a transmitter clock off by about 1 / (3 * stretch).
fn line(frames: &[Vec<u8>], skip: usize, stretch: i64) -> (Vec<bool>, Vec<u64>) {
    let mut line = vec![false; 400];
    line.extend([true; 6]);
    line.extend([false; 1200]);
    let mut data_starts = Vec::new();
    let mut halves = 0i64;
    for frame in frames {
        let preamble = &preamble()[skip..];
        for (index, level) in manchester_encode(&[preamble, &line_bits(frame)].concat()).into_iter().enumerate() {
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
        line.extend([false; 600]);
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
        levels.get((cycle - start) as usize).copied().unwrap_or(false)
    });
    h.enable(0b0010);
    let origin = origin.borrow().unwrap_or(h.cycle);
    for (index, frame) in frames.iter().enumerate() {
        let what = format!("skip {skip}, stretch {stretch}, frame {index} ({} bytes)", frame.len());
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
    let pins = Pins { in_base: 0, out_base: 0, set_base: 0, ..Pins::default() };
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

    let mut device_packets = 0;
    for seed in 0..3u8 {
        // The host sends a data packet (4.3k clocks), and a frame goes out
        // at the same time (1.5k clocks; short, so that it fits the RX FIFO
        // until the host reads it).
        let payload: Vec<u8> = (0..8).map(|i| seed.wrapping_mul(31).wrapping_add(i)).collect();
        let pid = if seed % 2 == 0 { 0xC3 } else { 0x4B };
        let data: Vec<u8> = [&[pid][..], &payload, &usb::crc16(&payload)].concat();
        host.borrow_mut().send(&data);
        let frame = frame(10 + seed, 20);
        send(&mut h, &pair, &frame);
        assert_eq!(usb_packet(&mut h, 2, data.len()), data, "round {seed}: the host's data packet");
        // The device's ACK goes out while the host reads the frame.
        for word in usb::frame(&[0xD2]) {
            h.write(reg::txf(3), word);
        }
        let (bytes, count) = receive(&mut h, None);
        assert_eq!(count as usize, 8 * (frame.len() + 4), "round {seed}: frame count");
        assert_eq!(bytes, with_fcs(&frame), "round {seed}: frame");
        let mut tries = 0;
        while host.borrow().sent.len() == device_packets || h.chip.uio_oe & 0b11 != 0 {
            h.ticks(400);
            tries += 1;
            assert!(tries < 100, "round {seed}: no ACK");
        }
        let sent = host.borrow().decode(&host.borrow().sent[device_packets]);
        assert_eq!(sent, [0xD2], "round {seed}: the device's ACK");
        device_packets += 1;
        assert_eq!(usb_packet(&mut h, 2, 1), [0xD2], "round {seed}: the device's own ACK");
    }
    let both = *both.borrow();
    assert!(both > 3 * 1000, "both pairs busy for {both} clocks only");
    assert_eq!(host.borrow().collisions, 0);
    assert_eq!(h.read(reg::IRQ), 0, "no flag left");
    Ok(())
}
