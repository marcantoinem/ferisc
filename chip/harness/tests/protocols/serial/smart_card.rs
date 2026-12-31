//! ISO 7816 smart cards.

use crate::bench::*;
use std::collections::VecDeque;

/// A T=0 smart card on the I/O line (GPIO 0, open drain with the card's
/// pull-up), timed by the CLK it gets from the chip: an etu is 372 of its
/// clock cycles. It answers each character it receives with the next
/// entry of `script` (bytes to send once that many characters came in),
/// signals a parity error on the received characters listed in `reject`,
/// and sends the characters listed in `bad_parity` once with a wrong
/// parity bit.
struct Card {
    t: u64,
    clk: bool,
    line: bool,
    low_from: u64,
    low_until: u64,
    rx: Option<(u64, Vec<bool>)>,
    rx_blocked_until: u64,
    received: Vec<Result<u8, u8>>,
    reject: Vec<usize>,
    script: VecDeque<(usize, Vec<u8>)>,
    queue: VecDeque<u8>,
    tx: Option<(u64, [bool; 10])>,
    tx_ready_at: u64,
    sent: usize,
    bad_parity: Vec<usize>,
    repeats: usize,
    /// The reader drove the line high while the card pulled it low.
    clashes: usize,
}

const ETU: u64 = 372;

impl Card {
    fn new(script: Vec<(usize, Vec<u8>)>, reject: Vec<usize>, bad_parity: Vec<usize>) -> Card {
        Card {
            t: 0,
            clk: false,
            line: true,
            low_from: 0,
            low_until: 0,
            rx: None,
            rx_blocked_until: 0,
            received: Vec::new(),
            reject,
            script: script.into(),
            queue: VecDeque::new(),
            tx: None,
            tx_ready_at: 0,
            sent: 0,
            bad_parity,
            repeats: 0,
            clashes: 0,
        }
    }

    /// The level the card drives (false = low), at card clock `t`.
    fn card_low(&self) -> bool {
        let signal = self.t >= self.low_from && self.t < self.low_until;
        let bit = self.tx.is_some_and(|(start, bits)| {
            let k = (self.t - start) / ETU;
            k < 10 && !bits[k as usize]
        });
        signal || bit
    }

    /// One system clock: `reader` is the reader's drive (None when it lets
    /// go), `clk` the CLK pin. Returns the line.
    fn clock(&mut self, reader: Option<bool>, clk: bool) -> bool {
        let rising = clk && !self.clk;
        self.clk = clk;
        if rising {
            self.t += 1;
            self.card_clock();
        }
        let card_low = self.card_low();
        if card_low && reader == Some(true) {
            self.clashes += 1;
        }
        !(card_low || reader == Some(false))
    }

    fn card_clock(&mut self) {
        let t = self.t;
        // Reception: a falling edge starts a character, sampled mid-etu.
        if self.tx.is_none() && self.rx.is_none() && t >= self.rx_blocked_until && !self.line {
            self.rx = Some((t, Vec::new()));
        }
        if let Some((start, bits)) = self.rx.as_mut() {
            let start = *start;
            if t >= start + ETU / 2 + ETU * bits.len() as u64 {
                bits.push(self.line);
            }
            if bits.len() == 10 {
                let byte = (1..9).fold(0u8, |b, i| b | u8::from(bits[i]) << (i - 1));
                let even = bits[1..10].iter().filter(|&&b| b).count() % 2 == 0;
                let index = self.received.len();
                if !even || self.reject.contains(&index) {
                    // Error signal from 10.5 etu, for an etu.
                    self.low_from = start + 21 * ETU / 2;
                    self.low_until = self.low_from + ETU;
                    self.reject.retain(|&r| r != index);
                    self.received.push(Err(byte));
                } else {
                    self.received.push(Ok(byte));
                    let good = self.received.iter().filter(|r| r.is_ok()).count();
                    if self.script.front().is_some_and(|(n, _)| *n == good) {
                        let (_, bytes) = self.script.pop_front().unwrap();
                        self.queue.extend(bytes);
                    }
                }
                self.rx = None;
                self.rx_blocked_until = start + 12 * ETU;
                // 16 etu between start bits in opposite directions.
                self.tx_ready_at = self.tx_ready_at.max(start + 16 * ETU);
            }
        }
        // Transmission.
        if self.tx.is_none() && self.rx.is_none() && t >= self.tx_ready_at && self.line {
            if let Some(&byte) = self.queue.front() {
                let mut bits = [false; 10];
                for i in 0..8 {
                    bits[1 + i] = byte >> i & 1 == 1;
                }
                bits[9] = byte.count_ones() % 2 == 1;
                if self.bad_parity.contains(&self.sent) {
                    bits[9] = !bits[9];
                }
                self.tx = Some((t, bits));
            }
        }
        if let Some((start, _)) = self.tx
            && t == start + 11 * ETU
        {
            if self.line {
                self.queue.pop_front();
                self.tx_ready_at = start + 12 * ETU;
            } else {
                // The reader's error signal: again, 2 etu after it.
                self.bad_parity.retain(|&b| b != self.sent);
                self.repeats += 1;
                self.tx_ready_at = start + 14 * ETU;
            }
            self.sent += 1;
            self.tx = None;
            self.rx_blocked_until = self.tx_ready_at.min(start + 13 * ETU);
        }
    }
}

#[test]
fn iso7816_t0_command_with_error_signalling() -> TestResult {
    use programs::{clock, iso7816};
    // CLK at 30 MHz (clock::square(1, 1) at CLKDIV 0), so an etu is 744
    // clocks: 24 steps of 31 clocks (CLKDIV 30).
    let (reader, clk) = (iso7816::reader(24), clock::square(1, 1));
    // SELECT (00 A4 04 00 02), the card's procedure byte (A4: send the
    // data), the data (3F 00), the status 90 00. The card sends the
    // procedure byte with a bad parity once and rejects the first data
    // byte once.
    let card = Rc::new(RefCell::new(Card::new(vec![(5, vec![0xA4]), (7, vec![0x90, 0x00])], vec![5], vec![0])));
    let model = card.clone();
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &reader);
        h.load_into(0b10, &clk);
        h.configure(0, &reader, SmSetup { clkdiv: 30, pins: Pins { out_base: 0, set_base: 0, in_base: 0, jmp_pin: 0, ..Pins::default() } });
        h.configure(1, &clk, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        h.set_external(move |chip, _| {
            let reader = (chip.uio_oe & 1 == 1).then_some(chip.uio_out & 1 == 1);
            let mut card = model.borrow_mut();
            let line = card.clock(reader, chip.uo_out & 1 == 1);
            card.line = line;
            chip.uio_in = (chip.uio_in & !1) | u8::from(line);
        });
        h.enable(0b11);
        let etu = 744;
        for b in [0x00, 0xA4, 0x04, 0x00, 0x02] {
            h.queue(0, iso7816::send(b));
        }
        // The procedure byte: first with its parity error, then again.
        h.write(Reg::txf(0), iso7816::RECEIVE);
        h.write(Reg::txf(0), iso7816::RECEIVE);
        assert_eq!(iso7816::received(h.receive(0)), Err(iso7816::ParityError(0xA4)));
        assert_eq!(iso7816::received(h.receive(0)), Ok(0xA4));
        // 16 etu after the card's character, the data, then the status.
        h.ticks(6 * etu);
        for b in [0x3F, 0x00] {
            h.queue(0, iso7816::send(b));
        }
        h.queue(0, iso7816::RECEIVE);
        h.queue(0, iso7816::RECEIVE);
        let (sw1, sw2) = (h.receive(0), h.receive(0));
        assert_eq!((iso7816::received(sw1), iso7816::received(sw2)), (Ok(0x90), Ok(0x00)), "{sw1:08x} {sw2:08x}");
        let card = card.borrow();
        assert_eq!(
            card.received,
            [Ok(0x00), Ok(0xA4), Ok(0x04), Ok(0x00), Ok(0x02), Err(0x3F), Ok(0x3F), Ok(0x00)],
            "the card got the header and the data, the first 3F twice"
        );
        assert_eq!(card.repeats, 1, "the card sent its procedure byte twice");
        assert_eq!(card.clashes, 0);
    })
}
