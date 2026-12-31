//! SD cards, on the SD bus and in SPI mode.

use crate::bench::*;
use std::collections::VecDeque;

/// What an SD card model answers: its registers and one 512-byte block.
struct SdRegisters {
    cid: [u8; 16],
    rca: u16,
    block: Vec<u8>,
}

impl SdRegisters {
    fn new() -> SdRegisters {
        // CID: manufacturer 0x03, "SD", "SU08G", rev 8.0, serial, date;
        // the last byte is its CRC-7 and the end bit.
        let mut cid = [0x03, b'S', b'D', b'S', b'U', b'0', b'8', b'G', 0x80, 0x12, 0x34, 0x56, 0x78, 0x01, 0x4A, 0];
        cid[15] = programs::sd::crc7(&cid[..15]) << 1 | 1;
        SdRegisters { cid, rca: 0x1234, block: (0..512).map(|i| (i * 7 + i / 256) as u8).collect() }
    }
}

/// A response's 48 bits: start, transmission bit 0, `index` (6 bits),
/// `payload` (32 bits), CRC-7 (or all ones) and end bit.
fn sd_response(index: u8, payload: u32, with_crc: bool) -> Vec<bool> {
    let head = [index & 0x3F, (payload >> 24) as u8, (payload >> 16) as u8, (payload >> 8) as u8, payload as u8];
    let crc = if with_crc { programs::sd::crc7(&head) } else { 0x7F };
    let mut bytes = head.to_vec();
    bytes.push(crc << 1 | 1);
    BitOrder::MsbFirst.to_bits(&bytes)
}

/// An SD card on the SD bus (1 bit): CLK, CMD (open, pulled up) and DAT0.
/// It reads a command on every rising edge of CLK and drives its answers
/// after the falling edges: the response 2 clocks after the command, a
/// data block 8 clocks after the response to CMD17.
struct SdBusCard {
    regs: SdRegisters,
    clk: bool,
    rx: Vec<bool>,
    cmd_out: VecDeque<bool>,
    dat_out: VecDeque<bool>,
    cmd_level: Option<bool>,
    dat_level: Option<bool>,
    app: bool,
    /// Commands received, with their CRC checked.
    log: Vec<(u8, u32)>,
}

impl SdBusCard {
    fn new() -> SdBusCard {
        SdBusCard { regs: SdRegisters::new(), clk: false, rx: Vec::new(), cmd_out: VecDeque::new(), dat_out: VecDeque::new(), cmd_level: None, dat_level: None, app: false, log: Vec::new() }
    }

    fn command(&mut self, bits: &[bool]) {
        let bytes: Vec<u8> = bits.chunks(8).map(|c| c.iter().fold(0u8, |b, &x| b << 1 | u8::from(x))).collect();
        assert_eq!(bytes[0] >> 6, 0b01, "start and transmission bits");
        assert_eq!(bytes[5], programs::sd::crc7(&bytes[..5]) << 1 | 1, "command CRC-7 and end bit");
        let (index, arg) = (bytes[0] & 0x3F, u32::from_be_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]));
        self.log.push((index, arg));
        let app = std::mem::take(&mut self.app);
        let response: Vec<bool> = match (app, index) {
            (_, 0) => vec![],
            (false, 8) => sd_response(8, arg & 0xFFF, true),
            (_, 55) => {
                self.app = true;
                sd_response(55, 0x120, true)
            }
            (true, 41) => sd_response(0x3F, 0xC0FF_8000, false), // ready, SDHC
            (false, 2) => {
                let mut bits = vec![false, false, true, true, true, true, true, true];
                bits.extend(BitOrder::MsbFirst.to_bits(&self.regs.cid));
                bits
            }
            (false, 3) => sd_response(3, u32::from(self.regs.rca) << 16 | 0x0500, true),
            (false, 7) => sd_response(7, 0x0700, true),
            (false, 17) => {
                let mut data = vec![true; 8];
                data.push(false);
                data.extend(BitOrder::MsbFirst.to_bits(&self.regs.block));
                data.extend(BitOrder::MsbFirst.to_word_bits(u32::from(programs::sd::crc16(&self.regs.block)), 16));
                data.push(true);
                self.dat_out.extend(std::iter::repeat_n(true, 2 + 48).chain(data));
                sd_response(17, 0x0900, true)
            }
            other => panic!("unexpected command {other:?}"),
        };
        if !response.is_empty() {
            self.cmd_out.extend([true, true]);
            self.cmd_out.extend(response);
        }
    }

    /// One system clock. Returns (CMD, DAT0).
    fn clock(&mut self, clk: bool, host_cmd: Option<bool>) -> (bool, bool) {
        let cmd = host_cmd.or(self.cmd_level).unwrap_or(true);
        if clk && !self.clk {
            // Rising edge: the card reads CMD.
            if self.cmd_level.is_none() && (!self.rx.is_empty() || !cmd) && self.cmd_out.is_empty() {
                self.rx.push(cmd);
                if self.rx.len() == 48 {
                    let bits = std::mem::take(&mut self.rx);
                    self.command(&bits);
                }
            }
        }
        if !clk && self.clk {
            // Falling edge: the card's next bits.
            self.cmd_level = self.cmd_out.pop_front();
            self.dat_level = self.dat_out.pop_front();
        }
        self.clk = clk;
        (host_cmd.or(self.cmd_level).unwrap_or(true), self.dat_level.unwrap_or(true))
    }
}

#[test]
fn sd_card_on_the_sd_bus() -> TestResult {
    use programs::sd::{self, Response};
    // DAT0 on GPIO 0, CMD on GPIO 1, CLK on GPIO 2 (side-set); 2 clocks a
    // step, so CLK runs at 7.5 MHz.
    let program = sd::bus();
    let card = Rc::new(RefCell::new(SdBusCard::new()));
    let model = card.clone();
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 1, set_base: 1, in_base: 0, jmp_pin: 1, side_base: 2 };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        h.set_external(move |chip, _| {
            let host_cmd = (chip.uio_oe & 0b10 != 0).then_some(chip.uio_out & 0b10 != 0);
            let clk = chip.uio_out & 0b100 != 0;
            let (cmd, dat) = model.borrow_mut().clock(clk, host_cmd);
            chip.uio_in = (chip.uio_in & !0b11) | u8::from(cmd) << 1 | u8::from(dat);
        });
        h.set_quad(true);
        h.enable(1);
        let run = |h: &mut Harness<'_>, index: u8, arg: u32, response: Response, data: usize| -> (Vec<u8>, Option<Vec<u8>>) {
            h.write_burst(Reg::txf(0), &sd::transaction(index, arg, response, data));
            let words: Vec<u32> = (0..sd::response_words(response)).map(|_| h.receive(0)).collect();
            let block = (data > 0).then(|| {
                let words: Vec<u32> = (0..sd::block_words(data)).map(|_| h.receive(0)).collect();
                sd::block(&words, data).expect("block CRC-16")
            });
            h.ticks(200);
            let resp = if response == Response::None { vec![] } else { sd::response(&words, response) };
            (resp, block)
        };
        run(&mut h, 0, 0, Response::None, 0);
        let (r7, _) = run(&mut h, 8, 0x1AA, Response::Short, 0);
        assert_eq!(r7[..5], [0x08, 0, 0, 0x01, 0xAA], "CMD8 echoes the check pattern");
        assert_eq!(r7[5], sd::crc7(&r7[..5]) << 1 | 1, "response CRC-7");
        run(&mut h, 55, 0, Response::Short, 0);
        let (r3, _) = run(&mut h, 41, 0x40FF_8000, Response::Short, 0);
        assert_eq!(r3, [0x3F, 0xC0, 0xFF, 0x80, 0x00, 0xFF], "OCR: powered up, SDHC");
        let (r2, _) = run(&mut h, 2, 0, Response::Long, 0);
        assert_eq!(r2[0], 0x3F);
        assert_eq!(r2[1..], card.borrow().regs.cid, "CID");
        let (r6, _) = run(&mut h, 3, 0, Response::Short, 0);
        let rca = u16::from_be_bytes([r6[1], r6[2]]);
        assert_eq!(rca, 0x1234);
        run(&mut h, 7, u32::from(rca) << 16, Response::Short, 0);
        let (r1, block) = run(&mut h, 17, 0, Response::Short, 512);
        assert_eq!(r1[..5], [17, 0, 0, 0x09, 0x00], "READ_SINGLE_BLOCK, transfer state");
        assert_eq!(block.as_deref(), Some(&card.borrow().regs.block[..]));
        let indices: Vec<u8> = card.borrow().log.iter().map(|c| c.0).collect();
        assert_eq!(indices, [0, 8, 55, 41, 2, 3, 7, 17]);
    })
}

/// An SD card in SPI mode (mode 0, selected all along): MOSI read on the
/// rising edges of SCK, MISO changed on the falling ones. Commands are
/// answered after one byte of 0xFF; CMD17 sends its block after one more.
struct SdSpiCard {
    regs: SdRegisters,
    sck: bool,
    bit: u8,
    rx: u8,
    out: u8,
    miso: bool,
    command: Vec<u8>,
    queue: VecDeque<u8>,
    app: bool,
    log: Vec<(u8, u32)>,
}

impl SdSpiCard {
    fn new() -> SdSpiCard {
        SdSpiCard { regs: SdRegisters::new(), sck: false, bit: 0, rx: 0, out: 0xFF, miso: true, command: Vec::new(), queue: VecDeque::new(), app: false, log: Vec::new() }
    }

    fn byte(&mut self, byte: u8) {
        if self.command.is_empty() && byte & 0xC0 != 0x40 {
            return;
        }
        self.command.push(byte);
        if self.command.len() < 6 {
            return;
        }
        let c = std::mem::take(&mut self.command);
        assert_eq!(c[5], programs::sd::crc7(&c[..5]) << 1 | 1, "command CRC-7");
        let (index, arg) = (c[0] & 0x3F, u32::from_be_bytes([c[1], c[2], c[3], c[4]]));
        self.log.push((index, arg));
        let app = std::mem::take(&mut self.app);
        let answer: Vec<u8> = match (app, index) {
            (_, 0) => vec![0x01],
            (false, 8) => vec![0x01, 0x00, 0x00, (arg >> 8) as u8 & 0xF, arg as u8],
            (_, 55) => {
                self.app = true;
                vec![0x01]
            }
            (true, 41) => vec![0x00],
            (false, 58) => vec![0x00, 0xC0, 0xFF, 0x80, 0x00],
            (false, 17) => {
                let crc = programs::sd::crc16(&self.regs.block);
                let mut a = vec![0x00, 0xFF, programs::sd::START_BLOCK];
                a.extend(&self.regs.block);
                a.extend(crc.to_be_bytes());
                a
            }
            other => panic!("unexpected command {other:?}"),
        };
        self.queue.push_back(0xFF);
        self.queue.extend(answer);
    }

    /// One system clock. Returns MISO.
    fn clock(&mut self, sck: bool, mosi: bool) -> bool {
        if sck && !self.sck {
            self.rx = self.rx << 1 | u8::from(mosi);
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                let byte = self.rx;
                self.byte(byte);
                self.out = self.queue.pop_front().unwrap_or(0xFF);
            }
        }
        if !sck && self.sck {
            self.miso = self.out >> (7 - self.bit) & 1 == 1;
        }
        self.sck = sck;
        self.miso
    }
}

#[test]
fn sd_card_in_spi_mode() -> TestResult {
    use programs::{sd, spi};
    // MOSI on GPIO 8, SCK on GPIO 9, MISO on input GPIO 8; CS held low.
    let program = spi::master_mode(0, 2, 2, 8);
    let card = Rc::new(RefCell::new(SdSpiCard::new()));
    let model = card.clone();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() } });
        h.set_external(move |chip, _| {
            let miso = model.borrow_mut().clock(chip.output(1), chip.output(0));
            chip.drive(0, miso);
        });
        h.enable(1);
        let exchange = |h: &mut Harness<'_>, words: Vec<u32>| -> Vec<u8> {
            let mut got = Vec::new();
            h.feed(0, &words, |h| h.drain(0, &mut got));
            while got.len() < words.len() {
                h.ticks(100);
                h.drain(0, &mut got);
            }
            got.iter().map(|&w| w as u8).collect()
        };
        // Each answer after the 6 command bytes and one byte of 0xFF.
        let r = exchange(&mut h, sd::spi_command(0, 0, 2));
        assert_eq!(r[7], 0x01, "CMD0: idle");
        let r = exchange(&mut h, sd::spi_command(8, 0x1AA, 6));
        assert_eq!(r[7..], [0x01, 0x00, 0x00, 0x01, 0xAA], "CMD8: R7");
        exchange(&mut h, sd::spi_command(55, 0, 2));
        let r = exchange(&mut h, sd::spi_command(41, 0x4000_0000, 2));
        assert_eq!(r[7], 0x00, "ACMD41: ready");
        let r = exchange(&mut h, sd::spi_command(58, 0, 6));
        assert_eq!(r[7..], [0x00, 0xC0, 0xFF, 0x80, 0x00], "CMD58: OCR");
        let r = exchange(&mut h, sd::spi_command(17, 0, 4 + 512 + 2));
        assert_eq!(r[7..10], [0x00, 0xFF, sd::START_BLOCK], "CMD17: R1, then the start token");
        let (data, crc) = r[10..].split_at(512);
        assert_eq!(data, card.borrow().regs.block);
        assert_eq!(u16::from_be_bytes([crc[0], crc[1]]), sd::crc16(data), "block CRC-16");
        let indices: Vec<u8> = card.borrow().log.iter().map(|c| c.0).collect();
        assert_eq!(indices, [0, 8, 55, 41, 58, 17]);
    })
}
