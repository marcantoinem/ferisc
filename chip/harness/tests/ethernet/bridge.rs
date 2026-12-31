//! Two ports bridged by the host.

use crate::bench::*;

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
                let burst = h.read_burst(Reg::rxf(self.rx_sm), ready.min(self.rx_depth));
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
                    self.got.push(h.read(Reg::rxf(self.rx_sm)));
                    assert!(
                        self.got.len() < 400,
                        "SM{}: no count word, FDEBUG {:08x}, cycle {}",
                        self.rx_sm,
                        h.read(Reg::FDEBUG),
                        h.cycle()
                    );
                }
                if !is_count(&self.got) {
                    return;
                }
                h.write(Reg::IRQ, 1 << self.frame_irq);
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
                    Crc::ETHERNET.remainder(&BitOrder::LsbFirst.to_bits(&bytes)) == 0xC704_DD7B;
                assert!(
                    fcs_ok,
                    "SM{}: FCS of a {}-byte frame, FDEBUG {:08x}",
                    self.rx_sm,
                    bytes.len(),
                    h.read(Reg::FDEBUG)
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
        let now = h.cycle();
        match self.sending.take() {
            None if now >= self.tx_free_at => {
                if let Some(queue) = self.out.pop_front() {
                    let first = queue.len().min(4);
                    h.write_burst(Reg::txf(self.tx_sm), &queue[..first]);
                    // The count word was in by the end of its own SPI word
                    // (chip select, command byte, one quad word: 34 SCK
                    // half periods, each `spi.half` half clocks); the transmitter takes it within one
                    // idle-loop turn (34 steps), then sends the preamble
                    // (64 bits).
                    let spi = 17 * h.spi_timing().sck_half_ticks as u64 + 8;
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
                    h.write_burst(Reg::txf(self.tx_sm), &queue[written..written + burst]);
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

/// A two-port 10BASE-T bridge on the four state machines: the host, in quad
/// mode, checks the FCS of each frame one port receives and queues the frame on
/// the other port's transmitter, which adds a new FCS.
///
/// Port A: receiver SM0 (GPIO 12), transmitter SM2 (GPIO 8 and 9). Port B:
/// receiver SM1 (GPIO 11), transmitter SM3 (GPIO 10 and 11). The receivers get
/// the 8-word FIFOs, since frames come when the partner sends them. A receiver
/// and a transmitter at full rate need 20 Mbit/s plus the SPI commands, dummy
/// cycles and status polls: SCK at the system clock carries that, SCK at clk /
/// 8 (30 Mbit/s raw in quad mode) does not.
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

/// Runs the bridge with the host's SCK half period `spi_half` (in half system
/// clocks) and `gap` idle clocks after each frame.
fn bridge(spi_half: usize, gap: usize) -> TestResult {
    let mut h = new_chip()?;
    h.set_spi_timing(SpiTiming {
        sck_half_ticks: spi_half,
        start_half_ticks: 0,
    });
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
    h.set_external(move |chip, cycle| {
        let start = *origin.borrow_mut().get_or_insert(cycle);
        let t = (cycle - start) as usize;
        let a = line_a.get(t).copied().unwrap_or(false);
        let b = line_b.get(t).copied().unwrap_or(false);
        chip.ui_in = (chip.ui_in & 0x3F) | u8::from(a) << 7 | u8::from(b) << 6;
        let mut sent = sink.borrow_mut();
        sent[0].push(chip.uo_out & 3);
        sent[1].push(chip.uo_out >> 2 & 3);
    });
    h.enable(0b1111);

    // A to B, B to A.
    let mut ways = [Direction::new(0, 3, 0, 8, 4), Direction::new(1, 2, 1, 8, 4)];
    let total = from_a.len() + from_b.len();
    let limit = h.cycle() + 400_000;
    loop {
        let done = ways.iter().map(|w| w.received.len()).sum::<usize>() == total;
        if done && ways.iter().all(|w| w.sending.is_none() && w.out.is_empty()) {
            break;
        }
        assert!(h.cycle() < limit, "the bridge stalled");
        // FSTAT and IRQ in one transaction: a burst on registers other
        // than the FIFOs moves to the next address.
        let polled = h.cycle();
        let status = h.read_burst(Reg::FSTAT, 2);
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
    let fdebug = h.read(Reg::FDEBUG);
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
            for (i, &level) in ManchesterCode.encode(&bits).iter().enumerate() {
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
