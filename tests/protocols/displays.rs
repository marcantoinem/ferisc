//! Displays, LEDs and shift registers: the programs of this family in
//! [docs/programs.md](../../docs/programs.md), on the whole chip.

use crate::bench::*;

#[test]
fn shift_register_chains() -> TestResult {
    use programs::shift_register;
    let out = shift_register::out(16);
    let input = shift_register::input(16);
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &out);
        h.load_into(0b10, &input);
        // 74HC595 x 2: SER GPIO 8, SRCLK GPIO 9, RCLK GPIO 10.
        h.configure(0, &out, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, side_base: 9, ..Pins::default() } });
        // 74HC165 x 2: QH on input GPIO 8, CLK GPIO 12, SH/LD GPIO 13.
        h.configure(1, &input, SmSetup { clkdiv: 1, pins: Pins { in_base: 8, side_base: 12, ..Pins::default() } });
        let latched = Rc::new(RefCell::new(Vec::new()));
        let sink = latched.clone();
        let (mut shift, mut srclk, mut rclk) = (0u16, false, false);
        let parallel = 0xBEEFu16;
        let (mut reg165, mut clk165) = (0u16, false);
        h.set_external(move |chip, _| {
            let (ser, sc, rc) = (chip.output(0), chip.output(1), chip.output(2));
            if sc && !srclk {
                shift = shift << 1 | u16::from(ser);
            }
            if rc && !rclk {
                sink.borrow_mut().push(shift);
            }
            (srclk, rclk) = (sc, rc);
            let (c, ld) = (chip.output(4), chip.output(5));
            if !ld {
                reg165 = parallel;
            } else if c && !clk165 {
                reg165 <<= 1;
            }
            clk165 = c;
            chip.drive(0, reg165 >> 15 & 1 == 1);
        });
        // SER, SRCLK and RCLK, then QH and the 165's CLK, for sigrok.
        let lines = h.capture(vec![Probe::output(0), Probe::output(1), Probe::output(2), Probe::input(0), Probe::output(4)]);
        h.enable(0b11);
        for v in [0xA5C3u32, 0x0001, 0x8000] {
            h.write(Reg::txf(0), v << 16);
        }
        h.write(Reg::txf(1), 0);
        h.ticks(400);
        assert_eq!(*latched.borrow(), [0xA5C3, 0x0001, 0x8000], "74HC595 outputs");
        assert_eq!(h.read(Reg::rxf(1)), u32::from(parallel), "74HC165 inputs");
        // Both chains read as 16-bit SPI words by sigrok.
        let a = Sigrok::decode("hc595", &lines.borrow(), 1_000_000, "spi:mosi=0:clk=1:wordsize=16", "spi=mosi-data");
        assert_eq!(a, ["A5C3", "01", "8000"]);
        let b = Sigrok::decode("hc165", &lines.borrow(), 1_000_000, "spi:miso=3:clk=4:wordsize=16", "spi=miso-data");
        assert_eq!(b, ["BEEF"]);
    })
}

#[test]
fn hd44780_display() -> TestResult {
    use programs::hd44780;
    // D4..D7 and RS on GPIO 8 to 12, E on GPIO 13; steps of 250 ns.
    let program = hd44780::write();
    let writes = Rc::new(RefCell::new(Vec::new()));
    let sink = writes.clone();
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 8, side_base: 13, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 14, pins });
        // The controller latches RS and the nibble as E falls.
        let mut e = false;
        let lines = h.capture(vec![Probe::output(5), Probe::output(0), Probe::output(1), Probe::output(2), Probe::output(3), Probe::output(4)]);
        h.set_external(move |chip, cycle| {
            let now = chip.output(5);
            if e && !now {
                sink.borrow_mut().push((cycle, chip.uo_out >> 4 & 1 == 1, chip.uo_out & 15));
            }
            e = now;
        });
        let mut words = hd44780::init();
        words.push(hd44780::cursor(1, 3));
        words.extend(hd44780::text("Hi!"));
        h.enable(1);
        h.feed(0, &words, |_| {});
        h.ticks(60 * 3000);
        let w = writes.borrow().clone();
        let us = |a: u64, b: u64| (b - a) / 60;
        // Four single nibbles into 4-bit mode, waiting 4.1 ms then 100 us.
        let first: Vec<u8> = w[..4].iter().map(|x| x.2).collect();
        assert_eq!(first, [3, 3, 3, 2]);
        assert!(us(w[0].0, w[1].0) >= 4100 && us(w[1].0, w[2].0) >= 100 && us(w[2].0, w[3].0) >= 100);
        // Then bytes, high nibble first.
        let bytes: Vec<(bool, u8, u64)> = w[4..].chunks(2).map(|p| (p[0].1, p[0].2 << 4 | p[1].2, p[1].0)).collect();
        let got: Vec<(bool, u8)> = bytes.iter().map(|b| (b.0, b.1)).collect();
        assert_eq!(
            got,
            [(false, 0x28), (false, 0x0C), (false, 0x06), (false, 0x01), (false, 0xC3), (true, b'H'), (true, b'i'), (true, b'!')]
        );
        // Each byte waits out the one before it: 1.52 ms after clear.
        for pair in bytes.windows(2) {
            let need = if pair[0].1 == 0x01 && !pair[0].0 { 1520 } else { 37 };
            assert!(us(pair[0].2, pair[1].2) >= need, "{:02x} then {:02x}", pair[0].1, pair[1].1);
        }
        assert!(us(w[3].0, w[5].0) >= 100);
        // sigrok's parallel bus decoder, latching D4..D7 and RS (bit 4) as
        // E falls, sees the same nibbles.
        let got = Sigrok::decode("hd44780", &lines.borrow(), 60_000_000, "parallel:clk=0:d0=1:d1=2:d2=3:d3=4:d4=5:clock_edge=falling", "parallel=item");
        let expected: Vec<String> = w.iter().map(|x| format!("{:02x}", u8::from(x.1) << 4 | x.2)).collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn apa102_and_max7219() -> TestResult {
    use programs::{apa102, max7219, shift_register, spi};
    // APA102 chain on SM0 (data GPIO 8, clock GPIO 9), MAX7219 on SM1
    // (DIN GPIO 10, CLK GPIO 11, LOAD GPIO 12).
    let leds = spi::master(2, 2, 32);
    let display = shift_register::out(16);
    let colours = [(255u8, 0u8, 0u8, 31u8), (0, 128, 255, 4)];
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &leds);
        h.load_into(0b10, &display);
        h.configure(0, &leds, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, side_base: 9, ..Pins::default() } });
        h.configure(1, &display, SmSetup { clkdiv: 0, pins: Pins { out_base: 10, side_base: 11, ..Pins::default() } });
        let led_bits = Rc::new(RefCell::new(Vec::new()));
        let latched = Rc::new(RefCell::new(Vec::new()));
        let (lsink, msink) = (led_bits.clone(), latched.clone());
        let (mut ck, mut mck, mut load, mut shift) = (false, false, false, 0u16);
        h.set_external(move |chip, _| {
            let c = chip.output(1);
            if c && !ck {
                lsink.borrow_mut().push(chip.output(0));
            }
            ck = c;
            let (d, m, l) = (chip.output(2), chip.output(3), chip.output(4));
            if m && !mck {
                shift = shift << 1 | u16::from(d);
            }
            if l && !load {
                msink.borrow_mut().push(shift);
            }
            (mck, load) = (m, l);
        });
        // The APA102 lines and the MAX7219's DIN, CLK and LOAD, for sigrok.
        let lines = h.capture(vec![Probe::output(0), Probe::output(1), Probe::output(2), Probe::output(3), Probe::output(4)]);
        h.enable(0b11);
        let words = apa102::frames(&colours);
        let mut setup = max7219::init(true, 8).to_vec();
        setup.extend(max7219::digits(&[1, 2, 3]));
        h.feed(0, &words, |_| {});
        h.feed(1, &setup, |_| {});
        h.ticks(400);
        let bits = led_bits.borrow();
        let frames: Vec<u32> = bits.chunks(32).map(|c| c.iter().fold(0u32, |v, &b| v << 1 | u32::from(b))).collect();
        assert_eq!(frames, [0, 0xFF00_00FF, 0xE4FF_8000, 0]);
        let regs: Vec<(u8, u8)> = latched.borrow().iter().map(|&w| ((w >> 8) as u8, w as u8)).collect();
        assert_eq!(regs, [(0x0F, 0), (0x0B, 7), (0x09, 0xFF), (0x0A, 8), (0x0C, 1), (1, 1), (2, 2), (3, 3)]);
        // sigrok has no APA102 decoder (its rgb_led_spi one is for 3-byte
        // LEDs): the frames as 32-bit SPI words. Its MAX7219 decoder reads
        // the registers, LOAD acting as an active-low chip select.
        let a = Sigrok::decode("apa102", &lines.borrow(), 1_000_000, "spi:mosi=0:clk=1:wordsize=32", "spi=mosi-data");
        assert_eq!(a, ["00", "FF0000FF", "E4FF8000", "00"]);
        let b = Sigrok::decode("max7219", &lines.borrow(), 1_000_000, "spi:mosi=2:clk=3:cs=4,max72xx", "max72xx");
        let expected = ["Scan limit: 8", "Decode: 0b11111111", "Intensity: 8", "Shutdown: off", "Digit 1: 01", "Digit 2: 02", "Digit 3: 03"];
        assert_eq!(b, expected);
    })
}

#[test]
fn i8080_display_bus() -> TestResult {
    use programs::parallel;
    // D0 to D7 on GPIO 0 to 7 (outputs), D/C on GPIO 8, /WR on GPIO 9.
    let program = parallel::i8080();
    let transfers = Rc::new(RefCell::new(Vec::new()));
    let sink = transfers.clone();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 0, side_base: 9, ..Pins::default() } });
        // /WR is low from reset until the program starts: the display
        // listens once it has seen /WR high (in a system, /CS high until then).
        let (mut wr, mut armed) = (false, false);
        h.set_external(move |chip, _| {
            let now = chip.output(1);
            if armed && now && !wr {
                sink.borrow_mut().push((chip.output(0), chip.uio_out));
            }
            armed |= now;
            wr = now;
        });
        h.enable(1);
        // Column address set: 0x2A, then four data bytes.
        let words = [parallel::command(0x2A), parallel::data(0), parallel::data(0), parallel::data(0), parallel::data(0xEF)];
        for w in words {
            h.write(Reg::txf(0), w);
        }
        h.ticks(100);
        assert_eq!(*transfers.borrow(), [(false, 0x2A), (true, 0), (true, 0), (true, 0), (true, 0xEF)]);
        assert_eq!(h.uio_oe(), 0xFF, "D0 to D7 driven");
    })
}
