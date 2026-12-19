//! Held-out round 2 (heldout/round2/README.md): protocols drawn from a
//! sealed pool, written with no RTL change, each judged by sigrok's
//! decoder for it on the recorded pads (see tests/sigrok.rs for the
//! method).

use ferisc::config::Pins;
use ferisc::{instr, programs};
use ferisc_test::Chip;
use ferisc_test::harness::{Harness, SmSetup, reg};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn with_chip(f: impl FnOnce(Harness<'_>)) -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    f(Harness::new(chip));
    Ok(())
}

fn out_pin(chip: &Chip<'_>, n: u8) -> bool {
    chip.uo_out >> n & 1 == 1
}

/// Queues `words` on TX FIFO `sm`, waiting while it is full; `idle` runs
/// after each word and on every wait.
fn feed(h: &mut Harness<'_>, sm: u8, words: &[u32], mut idle: impl FnMut(&mut Harness<'_>)) {
    for &w in words {
        while h.read(reg::FSTAT) >> (16 + sm) & 1 == 1 {
            h.ticks(20);
            idle(h);
        }
        h.write(reg::txf(sm), w);
        idle(h);
    }
}

/// Moves every word of RX FIFO `sm` into `into`.
fn drain(h: &mut Harness<'_>, sm: u8, into: &mut Vec<u32>) {
    while h.read(reg::FSTAT) >> (8 + sm) & 1 == 0 {
        into.push(h.read(reg::rxf(sm)));
    }
}

type Probe = Box<dyn Fn(&Chip<'_>) -> bool>;

/// Output GPIO `8 + n`.
fn output(n: u8) -> Probe {
    Box::new(move |chip| out_pin(chip, n))
}

/// Bidirectional GPIO `n` (0 to 7) as seen on the pad: the chip's level
/// when it drives it, else what the device models put on `uio_in`.
fn pad(n: u8) -> Probe {
    Box::new(move |chip| {
        if chip.uio_oe >> n & 1 == 1 {
            chip.uio_out >> n & 1 == 1
        } else {
            chip.uio_in >> n & 1 == 1
        }
    })
}

/// Records `probes` (sigrok channels 0 up, at most 16) after every rising
/// edge.
fn capture(h: &mut Harness<'_>, probes: Vec<Probe>) -> Rc<RefCell<Vec<u16>>> {
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        let word = probes.iter().enumerate().fold(0u16, |b, (i, p)| b | u16::from(p(chip)) << i);
        sink.borrow_mut().push(word);
    }));
    samples
}

/// Runs `sigrok-cli` on a capture with the decoder stack `decoders` and
/// returns the text of the annotations `annotations` selects, in order.
fn sigrok(name: &str, samples: &[u16], samplerate: u64, decoders: &str, annotations: &str) -> Vec<String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sigrok");
    std::fs::create_dir_all(&dir).expect("capture directory");
    let file = dir.join(format!("{name}.bin"));
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    std::fs::write(&file, bytes).expect("capture file");
    let input = format!("binary:numchannels=16:samplerate={samplerate}");
    let out = Command::new("sigrok-cli")
        .args(["-I", &input, "-i"])
        .arg(&file)
        .args(["-P", decoders, "-A", annotations])
        .output()
        .expect("sigrok-cli: run the tests in `nix develop .#sim`");
    assert!(out.status.success(), "sigrok-cli: {}", String::from_utf8_lossy(&out.stderr));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!err.contains("Traceback"), "the decoder failed: {err}");
    let text = String::from_utf8(out.stdout).expect("UTF-8 annotations");
    if std::env::var_os("SIGROK_SHOW").is_some() {
        println!("{name}:\n{text}");
    }
    text.lines().map(|l| l.split_once(": ").map_or(l, |x| x.1).to_string()).collect()
}

/// 7. Z80 bus cycles: `z80::bus` plays the CPU, a memory and an I/O port
/// answer the reads; sigrok's `z80` decoder disassembles the bus.
#[test]
fn z80_bus() -> TestResult {
    use programs::z80::{self, Cycle::*};
    // LD A,42h; OUT (10h),A; LD (8000h),A; IN A,(20h); HALT; NOP.
    let rom = [0x3Eu8, 0x42, 0xD3, 0x10, 0x32, 0x00, 0x80, 0xDB, 0x20, 0x76, 0x00, 0x00];
    let cycles = [Fetch, MemRead, Fetch, MemRead, IoWrite(0x42), Fetch, MemRead, MemRead, MemWrite(0x42), Fetch, MemRead, IoRead, Fetch, Fetch, Fetch];
    let program = z80::bus(4);
    let writes = Rc::new(RefCell::new(Vec::new()));
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 0, set_base: 8, in_base: 0, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 31)));
        // A memory with the program (read in order: no address lines) and
        // an I/O port that reads 5Ah; both drive D0 to D7 while /RD is low.
        let (mut next, mut rd, mut wr, log) = (0usize, true, true, writes.clone());
        h.external = Some(Box::new(move |chip, _| {
            let (m_rd, m_wr, mreq, iorq) = (out_pin(chip, 1), out_pin(chip, 2), out_pin(chip, 3), out_pin(chip, 4));
            if rd && !m_rd && !mreq {
                next += 1;
            }
            if wr && !m_wr {
                log.borrow_mut().push((!mreq, chip.uio_out));
            }
            let value = if !m_rd && !mreq { rom[(next - 1).min(rom.len() - 1)] } else if !m_rd && !iorq { 0x5A } else { 0xFF };
            chip.uio_in = value;
            rd = m_rd;
            wr = m_wr;
        }));
        let mut probes: Vec<Probe> = (0..8).map(pad).collect();
        probes.extend((0..5).map(output));
        let bus = capture(&mut h, probes);
        h.enable(1);
        let mut got = Vec::new();
        feed(&mut h, 0, &cycles.map(z80::cycle), |h| drain(h, 0, &mut got));
        h.ticks(200);
        drain(&mut h, 0, &mut got);
        assert_eq!(got.len(), cycles.len());
        assert_eq!(got[11], 0x5A, "IN read the port");
        assert_eq!(*writes.borrow(), [(false, 0x42), (true, 0x42)], "an I/O write, then a memory write");
        let text = sigrok("z80", &bus.borrow(), 1_000_000, "z80:d0=0:d1=1:d2=2:d3=3:d4=4:d5=5:d6=6:d7=7:m1=8:rd=9:wr=10:mreq=11:iorq=12", "z80");
        // The bytes of every cycle, and each instruction with the operand it
        // read or wrote.
        let expected = [
            "3E", "LD A,42h", "42", "D3", "OUT (10h),A", "10", "42", "42", "32", "00", "LD (8000h),A", "80", "42", "42", "DB",
            "IN A,(20h)", "20", "5A", "5A", "HALT", "76", "NOP", "00",
        ];
        assert_eq!(text, expected);
    })
}

/// 4. SIPI over LFAST: `parallel::out` plays the LFAST frames the host
/// builds (`lfast::frame`, `lfast::sipi`); sigrok's `lfast` decoder reads
/// the frames and `sipi` the transactions in them, CRCs checked.
#[test]
fn sipi_over_lfast() -> TestResult {
    use programs::lfast::{self, command};
    use programs::parallel;
    // Data channel A (4): a 4-byte write, a 4-byte read, the target's
    // answer and ACK frames, a trigger, a JTAG ID read; then one write whose
    // CRC is wrong.
    let transactions = [
        lfast::sipi(1, command::WRITE_4, 0, Some(0x4000_0010), Some(0xDEAD_BEEF)),
        lfast::sipi(2, command::READ_4, 0, Some(0x4000_0010), None),
        lfast::sipi(2, command::READ_ANSWER, 0, Some(0x4000_0010), Some(0xDEAD_BEEF)),
        lfast::sipi(3, command::TRIGGER, 1, None, None),
        lfast::sipi(4, command::READ_ID, 0, None, None),
    ];
    let mut bad = lfast::sipi(5, command::WRITE_4, 0, Some(0x4000_0014), Some(0x1234_5678));
    bad[11] ^= 1;
    let mut bits = vec![false; 32];
    for t in transactions.iter().chain([&bad]) {
        bits.extend(lfast::frame(4, t));
        bits.extend([false; 40]);
    }
    let words = parallel::pack(1, &bits.iter().map(|&b| u32::from(b)).collect::<Vec<_>>());
    let program = parallel::out(1, 4);
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, ..Pins::default() } });
        let line = capture(&mut h, vec![output(0)]);
        for &w in &words[..8] {
            h.write(reg::txf(0), w);
        }
        h.enable(1);
        feed(&mut h, 0, &words[8..], |_| {});
        h.ticks(16 * 32 * 9);
        // The line: one bit every 16 clocks, every bit as built.
        let samples = line.borrow();
        let start = samples.iter().position(|&s| s & 1 == 1).expect("the first sync bit") - 32 * 16;
        let played: Vec<bool> = (0..bits.len()).map(|i| samples[start + 16 * i + 8] & 1 == 1).collect();
        assert_eq!(played, bits);
        let got = sigrok("sipi", &samples, 1_000_000, "lfast:data=0,sipi", "sipi");
        let hex = |v: u32| v.to_be_bytes().map(|b| format!("{b:02X}")).to_vec();
        let mut expected: Vec<String> = Vec::new();
        let mut add = |tag: &str, name: &str, ch: &str, address: Option<u32>, data: Option<u32>, crc_ok: bool| {
            expected.extend([tag.to_string(), name.to_string(), ch.to_string()]);
            expected.extend(address.map(hex).unwrap_or_default());
            expected.extend(data.map(hex).unwrap_or_default());
            if crc_ok {
                expected.push("CRC OK".into());
            }
        };
        add("01", "Write 4 byte with ACK", "0", Some(0x4000_0010), Some(0xDEAD_BEEF), true);
        add("02", "Read 4 byte", "0", Some(0x4000_0010), None, true);
        add("02", "Read Answer with ACK", "0", Some(0x4000_0010), Some(0xDEAD_BEEF), true);
        add("03", "Trigger with ACK", "1", None, None, true);
        add("04", "Read 4-byte JTAG ID", "0", None, None, true);
        add("05", "Write 4 byte with ACK", "0", Some(0x4000_0014), Some(0x1234_5678), false);
        let crc = u16::from_be_bytes([bad[10], bad[11]]);
        expected.push(format!("Have {crc:02X} but calculated {:02X}", lfast::sipi_crc(&bad[..10])));
        expected.push("CRC mismatch".into());
        assert_eq!(got, expected);
    })
}

/// Sets input GPIO `8 + n` (`ui_in` bit `3 + n`).
fn drive(chip: &mut Chip<'_>, n: u8, level: bool) {
    let bit = 1 << (3 + n);
    chip.ui_in = if level { chip.ui_in | bit } else { chip.ui_in & !bit };
}

/// Input GPIO `8 + n`, as the chip sees it.
fn input(n: u8) -> Probe {
    Box::new(move |chip| chip.ui_in >> (3 + n) & 1 == 1)
}

/// An ATmega328P in programming mode on SPI mode 0 (MOSI GPIO 8, SCK GPIO
/// 9, MISO input GPIO 8): each byte echoes the byte before it, the fourth
/// byte of a read command is the answer. The flash page buffer and the
/// flash itself are modelled for the words written.
fn atmega328p() -> impl FnMut(&mut Chip<'_>, u64) {
    let (mut sck, mut bit, mut rx, mut tx, mut prev) = (false, 0usize, 0u8, 0u8, 0u8);
    let mut cmd = [0u8; 4];
    let mut flash = std::collections::HashMap::<(u16, bool), u8>::new();
    let mut page = std::collections::HashMap::<(u8, bool), u8>::new();
    let eeprom = |a: u16| (a as u8).wrapping_mul(13) ^ 0x5A;
    move |chip, _| {
        let now = out_pin(chip, 1);
        if now && !sck {
            rx = rx << 1 | u8::from(out_pin(chip, 0));
            bit += 1;
            if bit % 8 == 0 {
                let k = (bit / 8 - 1) % 4;
                cmd[k] = rx;
                prev = rx;
                if k == 3 {
                    let address = u16::from(cmd[1] & 0x0F) << 8 | u16::from(cmd[2]);
                    match cmd[0] {
                        0x40 | 0x48 => _ = page.insert((cmd[2] & 0x1F, cmd[0] == 0x48), cmd[3]),
                        0x4C => {
                            for ((w, high), b) in page.drain() {
                                flash.insert(((address & !0x1F) | u16::from(w), high), b);
                            }
                        }
                        0xAC if cmd[1] & 0x80 != 0 => flash.clear(),
                        _ => {}
                    }
                }
            }
        }
        if !now && sck && bit % 8 == 0 || bit == 0 && !sck && !now {
            // A new byte starts: what the target shifts out for it.
            let k = (bit / 8) % 4;
            tx = if k == 3 {
                let address = u16::from(cmd[1] & 0x0F) << 8 | u16::from(cmd[2]);
                match cmd[..3] {
                    [0x30, _, i] => [0x1E, 0x95, 0x0F][usize::from(i & 3).min(2)],
                    [0x50, 0x00, _] => 0x62,
                    [0x58, 0x08, _] => 0xD9,
                    [0x50, 0x08, _] => 0xFF,
                    [0x58, 0x00, _] => 0xFF,
                    [0xA0, _, _] => eeprom(u16::from(cmd[1] & 1) << 8 | u16::from(cmd[2])),
                    [0x20 | 0x28, _, _] => flash.get(&(address, cmd[0] == 0x28)).copied().unwrap_or(0xFF),
                    _ => prev,
                }
            } else {
                prev
            };
        }
        let out_bit = tx >> (7 - bit % 8) & 1 == 1;
        drive(chip, 0, out_bit);
        sck = now;
    }
}

/// 2. AVR in-system programming: `spi::master` with 32-bit frames sends the
/// commands of `avr_isp`; sigrok's `avr_isp` decoder (on `spi`) reads them
/// and the target's answers, and names the part from its signature.
#[test]
fn avr_isp_programmer() -> TestResult {
    use programs::{avr_isp as isp, spi};
    let commands = [
        isp::programming_enable(),
        isp::read_signature(0),
        isp::read_signature(1),
        isp::read_signature(2),
        isp::READ_FUSE_LOW,
        isp::READ_FUSE_HIGH,
        isp::READ_FUSE_EXTENDED,
        isp::READ_LOCK,
        isp::chip_erase(),
        isp::load_page(false, 3, 0x0C),
        isp::load_page(true, 3, 0x94),
        isp::write_page(0x40),
        isp::read_flash(false, 0x43),
        isp::read_flash(true, 0x43),
        isp::read_eeprom(0x10),
    ];
    let program = spi::master(4, 4, 32);
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() } });
        h.external = Some(Box::new(atmega328p()));
        let lines = capture(&mut h, vec![output(0), output(1), input(0)]);
        h.enable(1);
        let mut got = Vec::new();
        feed(&mut h, 0, &commands, |h| drain(h, 0, &mut got));
        while got.len() < commands.len() {
            h.ticks(512);
            drain(&mut h, 0, &mut got);
        }
        assert!(isp::in_sync(got[0]), "programming enable echoed: {:08x}", got[0]);
        let answers: Vec<u8> = got.iter().map(|&w| isp::reply(w)).collect();
        assert_eq!(answers[1..4], [0x1E, 0x95, 0x0F], "ATmega328P signature");
        assert_eq!(answers[12..15], [0x0C, 0x94, 0x5A ^ 0x10u8.wrapping_mul(13)]);
        // Every command, no "unexpected bytes in reply" warning (the decoder
        // checks the echoes). The decoder shows the page address of
        // Write Page as `cmd[2] << 5`: 0x40 there is 0x800.
        let text = sigrok("avr_isp", &lines.borrow(), 1_000_000, "spi:mosi=0:clk=1:miso=2,avr_isp", "avr_isp");
        let eeprom = format!("Read EEPROM Memory: [0x010]: 0x{:02x}", answers[14]);
        let expected = [
            "Programming enable",
            "Vendor code: 0x1e (Atmel)",
            "Part family / memory size: 0x95",
            "Part number: 0x0f",
            "Device: Atmel ATmega328P",
            "Read fuse bits: 0x62",
            "Read fuse high bits: 0xd9",
            "Read extended fuse bits: 0xff",
            "Read lock bits: 0xff",
            "Chip erase",
            "Load program memory page Low: [0x003]: 0x0c",
            "Load program memory page High: [0x003]: 0x94",
            "Write program memory page: 0x800",
            "Read program memory Low: [0x043]: 0x0c",
            "Read program memory High: [0x043]: 0x94",
            &eeprom,
        ];
        assert_eq!(text, expected);
    })
}

/// A 93C46 (64 words of 16 bits) on `microwire::master`: DI GPIO 8, SK
/// GPIO 9, CS GPIO 10 (active high), DO input GPIO 8. DI is read on the
/// rising edge of SK; a read puts a dummy 0, then the word, out on the
/// rising edges. Writes and erases need EWEN first.
fn eeprom_93c46(memory: Rc<RefCell<[u16; 64]>>) -> impl FnMut(&mut Chip<'_>, u64) {
    let (mut sk, mut cs, mut bits, mut command, mut dout) = (false, false, 0usize, 0u32, true);
    let (mut head, mut enabled) = (0u32, false);
    move |chip, _| {
        let (now, select) = (out_pin(chip, 1), out_pin(chip, 2));
        if select && !cs {
            bits = 0;
            command = 0;
            dout = true;
        }
        if !select && cs && bits >= 9 {
            // CS falls: a write or erase command ends. `head` is the start
            // bit, the opcode and the address.
            let (op, address) = (head >> 6 & 7, (head & 63) as usize);
            match (op, bits) {
                (0b100, _) => enabled = address >> 4 == 0b11,
                (0b101, 25) if enabled => memory.borrow_mut()[address] = command as u16,
                (0b111, _) if enabled => memory.borrow_mut()[address] = 0xFFFF,
                _ => {}
            }
        }
        if select && now && !sk {
            let di = out_pin(chip, 0);
            if bits > 0 || di {
                bits += 1;
                command = command << 1 | u32::from(di);
                if bits == 9 {
                    head = command;
                }
                if bits == 9 && head >> 6 == 0b110 {
                    dout = false; // the dummy 0
                } else if bits > 9 && head >> 6 == 0b110 {
                    let data = memory.borrow()[(head & 63) as usize];
                    let n = bits - 10;
                    dout = n >= 16 || data >> (15 - n) & 1 == 1;
                }
            }
        }
        sk = now;
        cs = select;
        drive(chip, 0, dout || !select);
    }
}

/// 8. 93xx Microwire EEPROM: `microwire::master` (a new program: SK, CS and
/// DI with DO read as SK falls) sends write enable, writes, reads, an
/// erase and write disable to a 93C46; sigrok's `eeprom93xx` decoder (on
/// `microwire`) reads every command, address and word.
#[test]
fn eeprom_93xx() -> TestResult {
    use programs::microwire as mw;
    let frames = [
        mw::for_master(mw::write_enable(6), 9),
        mw::for_master(mw::write(5, 0xBEEF, 6), 25),
        mw::for_master(mw::write(0x2A, 0x1234, 6), 25),
        mw::word(25, 0b110 << 22 | 5 << 16),
        mw::word(25, 0b110 << 22 | 0x2A << 16),
        mw::erase(5, 6),
        mw::word(25, 0b110 << 22 | 5 << 16),
        mw::write_disable(6),
        mw::for_master(mw::write(7, 0x5555, 6), 25),
        mw::word(25, 0b110 << 22 | 7 << 16),
    ];
    let memory = Rc::new(RefCell::new(std::array::from_fn::<u16, 64, _>(|i| (i as u16).wrapping_mul(0x9E37))));
    let before7 = memory.borrow()[7];
    let program = mw::master(4);
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() } });
        h.external = Some(Box::new(eeprom_93c46(memory.clone())));
        let lines = capture(&mut h, vec![output(2), output(1), output(0), input(0)]);
        h.enable(1);
        let mut got = Vec::new();
        feed(&mut h, 0, &frames, |h| drain(h, 0, &mut got));
        while got.len() < frames.len() {
            h.ticks(400);
            drain(&mut h, 0, &mut got);
        }
        let read = |w: u32| w as u16;
        assert_eq!([read(got[3]), read(got[4]), read(got[6]), read(got[9])], [0xBEEF, 0x1234, 0xFFFF, before7]);
        let text = sigrok("eeprom93xx", &lines.borrow(), 1_000_000, "microwire:cs=0:sk=1:si=2:so=3,eeprom93xx:addresssize=6:wordsize=16", "eeprom93xx");
        let op = |name: &str, address: u16, data: Option<u16>| {
            let mut v = vec![name.to_string(), format!("Address: 0x{address:04x}")];
            v.extend(data.map(|d| format!("Data: 0x{d:04x}")));
            v
        };
        let mut expected = vec!["Write enable".to_string()];
        expected.extend(op("Write word", 5, Some(0xBEEF)));
        expected.extend(op("Write word", 0x2A, Some(0x1234)));
        expected.extend(op("Read word", 5, Some(0xBEEF)));
        expected.extend(op("Read word", 0x2A, Some(0x1234)));
        expected.extend(op("Erase word", 5, None));
        expected.extend(op("Read word", 5, Some(0xFFFF)));
        expected.push("Write disable".into());
        // Refused by the part (write disabled): the old word reads back.
        expected.extend(op("Write word", 7, Some(0x5555)));
        expected.extend(op("Read word", 7, Some(before7)));
        assert_eq!(text, expected);
    })
}

/// An X2444 on `microwire::master` (DI GPIO 8, SK GPIO 9, CS GPIO 10
/// active high, DO input GPIO 8): instructions read on the rising edge of
/// SK, a READ puts the word out on the falling edges after it.
fn x2444(store: Rc<RefCell<([u16; 16], [u16; 16])>>) -> impl FnMut(&mut Chip<'_>, u64) {
    let (mut sk, mut cs, mut bits, mut shift, mut dout) = (false, false, 0usize, 0u32, true);
    let (mut instruction, mut latch, mut out) = (0u8, false, 0u16);
    move |chip, _| {
        let (now, select) = (out_pin(chip, 1), out_pin(chip, 2));
        if select && !cs {
            bits = 0;
            shift = 0;
            dout = true;
        }
        if !select && cs {
            let a = usize::from(instruction >> 3 & 15);
            let mut s = store.borrow_mut();
            match instruction & 0x87 {
                0x83 if bits == 24 && latch => s.0[a] = shift as u16,
                0x84 if bits == 8 => latch = true,
                0x80 if bits == 8 => latch = false,
                0x81 if bits == 8 && latch => s.1 = s.0,
                0x85 if bits == 8 => {
                    s.0 = s.1;
                    latch = false;
                }
                _ => {}
            }
        }
        if select && now && !sk {
            bits += 1;
            shift = shift << 1 | u32::from(out_pin(chip, 0));
            if bits == 8 {
                instruction = shift as u8;
                out = store.borrow().0[usize::from(instruction >> 3 & 15)];
            }
        }
        if select && !now && sk && bits >= 8 && instruction & 0x86 == 0x86 {
            let n = bits - 8;
            dout = n >= 16 || out >> (15 - n) & 1 == 1;
        }
        sk = now;
        cs = select;
        drive(chip, 0, dout || !select);
    }
}

/// 6. Xicor X2444M: `microwire::master` sends recall, write enable,
/// writes, reads, store, sleep and write disable; sigrok's `x2444m`
/// decoder (on `spi`, CS active high) reads each one.
#[test]
fn x2444m_novram() -> TestResult {
    use programs::{microwire, x2444m as x};
    let frames = [
        x::command(x::RCL),
        x::command(x::WREN),
        x::write(3, 0xCAFE),
        x::write(15, 0x0102),
        x::read(3),
        x::command(x::STO),
        x::write(3, 0x0000),
        x::read(3),
        x::command(x::RCL),
        x::read(3),
        x::read(15),
        x::command(x::WRDS),
        x::command(x::SLEEP),
    ];
    let store = Rc::new(RefCell::new(([0u16; 16], [0xFFFFu16; 16])));
    let program = microwire::master(4);
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() } });
        h.external = Some(Box::new(x2444(store.clone())));
        let lines = capture(&mut h, vec![output(2), output(1), output(0), input(0)]);
        h.enable(1);
        let mut got = Vec::new();
        feed(&mut h, 0, &frames, |h| drain(h, 0, &mut got));
        while got.len() < frames.len() {
            h.ticks(400);
            drain(&mut h, 0, &mut got);
        }
        let read = |w: u32| w as u16;
        assert_eq!([read(got[4]), read(got[7]), read(got[9]), read(got[10])], [0xCAFE, 0x0000, 0xCAFE, 0x0102], "store and recall");
        let text = sigrok("x2444m", &lines.borrow(), 1_000_000, "spi:cs=0:clk=1:mosi=2:miso=3:cs_polarity=active-high,x2444m", "x2444m");
        assert_eq!(
            text,
            [
                "RCL", "WREN", "WRITE: 0x3 => 0xcafe", "WRITE: 0xf => 0x0102", "READ: 0x3 => 0xcafe", "STO",
                "WRITE: 0x3 => 0x0000", "READ: 0x3 => 0x0000", "RCL", "READ: 0x3 => 0xcafe", "READ: 0xf => 0x0102",
                "WRDS", "SLEEP",
            ]
        );
    })
}
