//! Game controllers read by shift register.

use crate::bench::*;

/// A NES or SNES pad (4021): LATCH high loads the buttons, each CLOCK
/// rising edge shifts the next one out; DATA is low for a pressed button,
/// high past the last one.
struct Pad4021 {
    pressed: u32,
    bits: u32,
    index: u32,
    clock: bool,
    latches: u32,
}

impl Pad4021 {
    fn clock(&mut self, clock: bool, latch: bool) -> bool {
        if latch {
            if self.index != 0 || self.latches == 0 {
                self.latches += 1;
            }
            self.index = 0;
        } else if clock && !self.clock {
            self.index += 1;
        }
        self.clock = clock;
        self.index >= self.bits || self.pressed >> self.index & 1 == 0
    }
}

#[test]
fn nes_and_snes_gamepads() -> TestResult {
    use programs::nes;
    Harness::with_chip(|mut h| {
        let pad = Rc::new(RefCell::new(Pad4021 { pressed: 0, bits: 8, index: 0, clock: true, latches: 0 }));
        let model = pad.clone();
        // CLOCK on GPIO 8, LATCH on GPIO 9, DATA on input GPIO 8; steps of
        // 5 clocks instead of 1 us.
        let (nes8, snes) = (nes::read(8, 6), nes::read(16, 6));
        let latch_high = Rc::new(RefCell::new(0usize));
        let latch_count = latch_high.clone();
        h.set_external(move |chip, _| {
            if chip.output(1) {
                *latch_count.borrow_mut() += 1;
            }
            let data = model.borrow_mut().clock(chip.output(0), chip.output(1));
            chip.drive(0, data);
        });
        let pads = h.capture(vec![Probe::output(0), Probe::input(0), Probe::output(1)]);
        for (program, bits, pressed) in [(&nes8, 8u8, 0b1001_0001u32), (&snes, 16, 0b0000_1101_0000_0110)] {
            h.load_into(0b01, program);
            h.configure(0, program, SmSetup { clkdiv: 4, pins: Pins { side_base: 8, in_base: 8, ..Pins::default() } });
            {
                let mut p = pad.borrow_mut();
                p.pressed = pressed;
                p.bits = u32::from(bits);
            }
            h.restart(0b01, 0b01);
            *latch_high.borrow_mut() = 0;
            h.write(Reg::txf(0), 0);
            let word = h.receive(0);
            assert_eq!(nes::buttons(word, bits), pressed, "{bits} buttons: {word:08x}");
            // LATCH: 12 steps of 5 clocks.
            assert_eq!(*latch_high.borrow(), 60, "latch pulse");
        }
        assert_eq!(pad.borrow().latches, 2);
        // sigrok's NES gamepad decoder on its SPI decoder (steps of 5 clocks
        // are 1 us).
        let got = Sigrok::decode("nes", &pads.borrow(), 5_000_000, "spi:clk=0:miso=1:cpol=1:cpha=0,nes_gamepad", "nes_gamepad");
        // It knows the NES names only: the SNES read is two NES bytes (Y and
        // Select, then A, L and R in SNES terms).
        assert_eq!(got, ["A + North + East", "B + Select", "A + Select + Start"]);
    })
}

/// A PlayStation digital pad on SPI mode 3, LSB first: it shifts out on
/// the falling edges of CLK and reads COMMAND on the rising ones; it
/// answers a poll (0x01, 0x42, 0, 0, 0) with 0xFF, 0x41, 0x5A and its two
/// button bytes (0: pressed).
struct PsxPad {
    buttons: u16,
    clk: bool,
    bit: u8,
    byte: usize,
    rx: u8,
    received: Vec<u8>,
    data: bool,
}

impl PsxPad {
    fn answer(&self, index: usize) -> u8 {
        let b = (!self.buttons).to_le_bytes();
        [0xFF, 0x41, 0x5A, b[0], b[1]].get(index).copied().unwrap_or(0xFF)
    }

    fn clock(&mut self, clk: bool, command: bool) -> bool {
        if !clk && self.clk {
            self.data = self.answer(self.byte) >> self.bit & 1 == 1;
        }
        if clk && !self.clk {
            self.rx |= u8::from(command) << self.bit;
            self.bit += 1;
            if self.bit == 8 {
                self.received.push(self.rx);
                self.rx = 0;
                self.bit = 0;
                self.byte += 1;
            }
        }
        self.clk = clk;
        self.data
    }
}

#[test]
fn playstation_controller() -> TestResult {
    use programs::{psx, spi};
    // COMMAND on GPIO 8, CLK on GPIO 9 (side-set), DATA on input GPIO 8;
    // ATT held low by the host.
    let program = spi::master_mode(3, 4, 4, 8);
    let pad = Rc::new(RefCell::new(PsxPad { buttons: 0x4021, clk: true, bit: 0, byte: 0, rx: 0, received: Vec::new(), data: true }));
    let model = pad.clone();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() } });
        h.set_external(move |chip, _| {
            let data = model.borrow_mut().clock(chip.output(1), chip.output(0));
            chip.drive(0, data);
        });
        h.enable(0b01);
        h.ticks(50);
        let pads = h.capture(vec![Probe::output(1), Probe::output(0), Probe::input(0)]);
        // Selected now: CLK went high when the program started.
        {
            let mut p = pad.borrow_mut();
            (p.bit, p.rx) = (0, 0);
        }
        let mut answer = Vec::new();
        for word in psx::poll() {
            h.write(Reg::txf(0), word);
            answer.push(h.receive(0));
        }
        let bytes = psx::bytes(&answer);
        assert_eq!(pad.borrow().received, [0x01, 0x42, 0x00, 0x00, 0x00], "the pad got the poll LSB first");
        assert_eq!(bytes[1..3], [0x41, 0x5A]);
        assert_eq!(psx::buttons(&bytes), Some(0x4021), "Select, Start... as sent");
        // sigrok's SPI decoder, mode 3, LSB first.
        // Each byte: the pad's, then the console's.
        let got = Sigrok::decode("psx", &pads.borrow(), 60_000_000, "spi:clk=0:mosi=1:miso=2:cpol=1:cpha=1:bitorder=lsb-first", "spi=mosi-data:miso-data");
        assert_eq!(got, ["FF", "01", "41", "42", "5A", "00", "DE", "00", "BF", "00"]);
    })
}
