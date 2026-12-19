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

/// The 16 states of a JTAG TAP controller (IEEE 1149.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tap {
    Reset,
    Idle,
    SelectDr,
    CaptureDr,
    ShiftDr,
    Exit1Dr,
    PauseDr,
    Exit2Dr,
    UpdateDr,
    SelectIr,
    CaptureIr,
    ShiftIr,
    Exit1Ir,
    PauseIr,
    Exit2Ir,
    UpdateIr,
}

impl Tap {
    fn next(self, tms: bool) -> Tap {
        use Tap::*;
        match (self, tms) {
            (Reset, true) => Reset,
            (Reset, false) | (Idle, false) | (UpdateDr, false) | (UpdateIr, false) => Idle,
            (Idle, true) | (UpdateDr, true) | (UpdateIr, true) => SelectDr,
            (SelectDr, false) => CaptureDr,
            (SelectDr, true) => SelectIr,
            (CaptureDr, false) | (ShiftDr, false) | (Exit2Dr, false) => ShiftDr,
            (CaptureDr, true) | (ShiftDr, true) => Exit1Dr,
            (Exit1Dr, false) | (PauseDr, false) => PauseDr,
            (Exit1Dr, true) | (Exit2Dr, true) => UpdateDr,
            (PauseDr, true) => Exit2Dr,
            (SelectIr, false) => CaptureIr,
            (SelectIr, true) => Reset,
            (CaptureIr, false) | (ShiftIr, false) | (Exit2Ir, false) => ShiftIr,
            (CaptureIr, true) | (ShiftIr, true) => Exit1Ir,
            (Exit1Ir, false) | (PauseIr, false) => PauseIr,
            (Exit1Ir, true) | (Exit2Ir, true) => UpdateIr,
            (PauseIr, true) => Exit2Ir,
        }
    }
}

/// An STM32F103 JTAG chain: TDI enters the boundary-scan TAP (5-bit IR,
/// IDCODE 0x06410041 after reset, else BYPASS), whose TDO feeds the
/// Cortex-M3 TAP (ADIv5 JTAG-DP, 4-bit IR, IDCODE 0x3BA00477) that drives
/// TDO. The DP keeps CTRL/STAT (power-up requests acknowledged at once)
/// and SELECT; its AHB-AP has CSW, TAR, DRW over a word memory and IDR.
/// A read's data comes out in the next DPACC / APACC scan. TDI GPIO 8,
/// TMS 9, TCK 10, TDO input GPIO 11 (changes as TCK falls).
fn stm32f103() -> impl FnMut(&mut Chip<'_>, u64) {
    use programs::jtag::arm_dp::*;
    let (mut state, mut tck, mut tdo) = (Tap::Reset, false, true);
    let (mut m3_ir, mut bs_ir, mut shift, mut len) = (IDCODE, 0b00001u64, 0u64, 0usize);
    let (mut ctrl, mut select, mut csw, mut tar, mut pending) = (0u32, 0u32, 0u32, 0u32, 0u32);
    let mut memory = std::collections::HashMap::<u32, u32>::new();
    move |chip, _| {
        let (tdi, tms, clock) = (out_pin(chip, 0), out_pin(chip, 1), out_pin(chip, 2));
        let m3_len = match m3_ir {
            IDCODE => 32,
            DPACC | APACC | ABORT => 35,
            _ => 1,
        };
        if clock && !tck {
            match state {
                Tap::CaptureIr => (shift, len) = (0b00001 << 4 | 0b0001, 9),
                Tap::CaptureDr => {
                    let m3 = match m3_ir {
                        IDCODE => 0x3BA0_0477,
                        DPACC | APACC => u64::from(pending) << 3 | OK,
                        _ => 0,
                    };
                    let bs = if bs_ir == 0b00001 { (0x0641_0041u64, 32) } else { (0, 1) };
                    (shift, len) = (bs.0 << m3_len | m3, m3_len + bs.1);
                }
                Tap::ShiftIr | Tap::ShiftDr => shift = shift >> 1 | u64::from(tdi) << (len - 1),
                _ => {}
            }
            state = state.next(tms);
            match state {
                Tap::Reset => (m3_ir, bs_ir) = (IDCODE, 0b00001),
                Tap::UpdateIr => (m3_ir, bs_ir) = (shift & 0xF, shift >> 4 & 0x1F),
                Tap::UpdateDr if m3_ir == DPACC || m3_ir == APACC => {
                    let bits = shift & ((1 << 35) - 1);
                    let (data, a, read) = ((bits >> 3) as u32, (bits >> 1 & 3) as u8, bits & 1 == 1);
                    if m3_ir == DPACC {
                        match (a, read) {
                            (CTRL_STAT, false) => ctrl = data & 0x5000_0000 | (data & 0x5000_0000) << 1,
                            (CTRL_STAT, true) => pending = ctrl,
                            (SELECT, false) => select = data,
                            (SELECT, true) => pending = select,
                            (RDBUFF, true) => {} // the last result, unchanged
                            _ => {}
                        }
                    } else {
                        match ((select & 0xF0) | u32::from(a) << 2, read) {
                            (0x00, false) => csw = data,
                            (0x00, true) => pending = csw,
                            (0x04, false) => tar = data,
                            (0x04, true) => pending = tar,
                            (0x0C, false) => {
                                memory.insert(tar, data);
                            }
                            (0x0C, true) => pending = memory.get(&tar).copied().unwrap_or(0),
                            (0xFC, true) => pending = 0x2477_0011,
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        } else if !clock && tck {
            tdo = match state {
                Tap::ShiftDr | Tap::ShiftIr => shift & 1 == 1,
                _ => true,
            };
        }
        tck = clock;
        drive(chip, 3, tdo);
    }
}

/// 5. STM32 JTAG: `jtag::probe` talks to the two-TAP chain of an STM32F103
/// (boundary scan in BYPASS, Cortex-M3 debug port): IDCODE, debug power-up
/// through CTRL/STAT, a memory write and read through the AHB-AP. sigrok's
/// `jtag_stm32` decodes one DR scan after each IR scan, so every access is
/// preceded by its IR scan.
#[test]
fn jtag_stm32_debug_port() -> TestResult {
    use programs::jtag::{self, arm_dp::*};
    const BS_BYPASS: u64 = 0b11111 << 4;
    // An access: the IR scan, then the 35 bits plus the BS TAP's bypass bit.
    let access = |ir: u64, data: u32, a: u8, read: bool| {
        [jtag::scan(true, BS_BYPASS | ir, 9), jtag::scan(false, access(data, a, read), 36)].concat()
    };
    let scans = [
        [jtag::reset(), jtag::scan(true, BS_BYPASS | IDCODE, 9), jtag::scan(false, 0, 33)].concat(),
        access(DPACC, 0x5000_0000, CTRL_STAT, false),
        access(DPACC, 0, CTRL_STAT, true),
        access(DPACC, 0, RDBUFF, true),
        access(DPACC, 0xF0, SELECT, false),
        access(APACC, 0, 3, true), // IDR (bank 0xF, register 0xC)
        access(DPACC, 0, SELECT, false),
        access(APACC, 0x2300_0002, 0, false), // CSW: 32-bit, no increment
        access(APACC, 0x2000_0000, 1, false), // TAR
        access(APACC, 0xCAFE_F00D, 3, false), // DRW
        access(APACC, 0, 3, true),
        access(DPACC, 0, RDBUFF, true),
        [jtag::scan(true, 0x1FF, 9), jtag::scan(false, 0b01, 2)].concat(),
    ];
    let program = jtag::probe(2, 2);
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, side_base: 10, in_base: 11, ..Pins::default() } });
        h.external = Some(Box::new(stm32f103()));
        let lines = capture(&mut h, vec![output(0), output(1), output(2), input(3)]);
        h.enable(1);
        let mut tdo = Vec::new();
        for pairs in &scans {
            let mut words = Vec::new();
            feed(&mut h, 0, &jtag::pack(pairs), |h| drain(h, 0, &mut words));
            while words.len() < pairs.len() / 32 + 1 {
                h.ticks(64);
                drain(&mut h, 0, &mut words);
            }
            tdo.push(jtag::unpack(&words, pairs.len()));
        }
        h.ticks(64);
        // The probe's own reading of the last RDBUFF scan: ACK OK, the word.
        let bits = &tdo[11][15 + 3..15 + 3 + 35]; // after the 15 pairs of the IR scan
        let value = bits.iter().rev().fold(0u64, |v, &b| v << 1 | u64::from(b));
        assert_eq!(result(value), (OK, 0xCAFE_F00D));

        let text = sigrok(
            "jtag_stm32",
            &lines.borrow(),
            8_000_000,
            "jtag:tdi=0:tms=1:tck=2:tdo=3,jtag_stm32",
            "jtag_stm32=command:item",
        );
        let ok = |data: u32| format!("Previous transaction result: DATA: 0x{data:x}, ACK: OK/FAULT");
        let request = |data: u32, a: &str, read: bool| {
            format!("New transaction: DATA: 0x{data:x}, A: {a}, RnW: {}", if read { "Read request" } else { "Write request" })
        };
        let expected = [
            "IR: IDCODE".to_string(),
            "Continuation code: 0x4".into(),
            "Identity code: 0x3b".into(),
            "IDCODE: 0x3ba00477 (ARM Ltd.: JTAG-DP/JTAG-DP)".into(),
            "IR: DPACC".into(),
            request(0x5000_0000, "DP CTRL/STAT", false),
            ok(0),
            "IR: DPACC".into(),
            request(0, "DP CTRL/STAT", true),
            ok(0),
            "IR: DPACC".into(),
            request(0, "DP RDBUFF", true),
            ok(0xF000_0000),
            "IR: DPACC".into(),
            request(0xF0, "DP SELECT", false),
            ok(0xF000_0000),
            "IR: APACC".into(),
            request(0, "11", true),
            ok(0xF000_0000),
            "IR: DPACC".into(),
            request(0, "DP SELECT", false),
            ok(0x2477_0011),
            "IR: APACC".into(),
            request(0x2300_0002, "00", false),
            ok(0x2477_0011),
            "IR: APACC".into(),
            request(0x2000_0000, "01", false),
            ok(0x2477_0011),
            "IR: APACC".into(),
            request(0xCAFE_F00D, "11", false),
            ok(0x2477_0011),
            "IR: APACC".into(),
            request(0, "11", true),
            ok(0x2477_0011),
            "IR: DPACC".into(),
            request(0, "DP RDBUFF", true),
            ok(0xCAFE_F00D),
            "IR: BYPASS".into(),
            "BYPASS: 01".into(),
        ];
        assert_eq!(text, expected);
    })
}

/// An ST M24C02 (256 bytes, 16-byte pages, address 0x50) on the I2C bus:
/// SDA GPIO 0, SCL GPIO 1, both open drain with pull-ups (a line is low
/// when the chip drives its direction or the EEPROM pulls it). A write is
/// committed at STOP and keeps the EEPROM busy (no ACK) for `busy` clocks.
/// Page writes wrap inside their page; reads go on from the address counter.
fn m24c02(memory: Rc<RefCell<[u8; 256]>>, busy: u64) -> impl FnMut(&mut Chip<'_>, u64) {
    #[derive(PartialEq)]
    enum Mode {
        Idle,
        Address,
        Write,
        Read,
    }
    let (mut mode, mut bit, mut shift, mut low) = (Mode::Idle, 0u8, 0u8, false);
    let (mut counter, mut pointer_set, mut acked, mut ready_at) = (0u8, false, false, 0u64);
    let (mut staged, mut last_sda, mut last_scl) = (Vec::<(u8, u8)>::new(), true, true);
    move |chip, cycle| {
        let scl = chip.uio_oe & 2 == 0;
        let sda = chip.uio_oe & 1 == 0 && !low;
        if scl && last_scl && sda != last_sda {
            if !sda {
                (mode, bit, shift, low) = (Mode::Address, 0, 0, false); // START
            } else {
                // STOP: commit the page write, inside its page.
                for &(address, value) in &staged {
                    memory.borrow_mut()[usize::from(address)] = value;
                }
                if !staged.is_empty() {
                    ready_at = cycle + busy;
                }
                staged.clear();
                (mode, low) = (Mode::Idle, false);
            }
        } else if scl && !last_scl && mode != Mode::Idle {
            if bit < 8 && mode != Mode::Read {
                shift = shift << 1 | u8::from(sda);
            } else if bit == 8 && mode == Mode::Read {
                acked = !sda;
            }
            bit += 1; // rising edges of SCL in this byte
        } else if !scl && last_scl && mode != Mode::Idle {
            match bit {
                0 => {} // SCL falling after START
                8 => {
                    low = match mode {
                        Mode::Address => {
                            if shift >> 1 == 0x50 && cycle >= ready_at {
                                if shift & 1 == 1 {
                                    (mode, acked) = (Mode::Read, true);
                                } else {
                                    (mode, pointer_set) = (Mode::Write, false);
                                }
                                true
                            } else {
                                mode = Mode::Idle;
                                false
                            }
                        }
                        Mode::Write => {
                            if pointer_set {
                                staged.push((counter, shift));
                                counter = counter & 0xF0 | counter.wrapping_add(1) & 0x0F;
                            } else {
                                (counter, pointer_set) = (shift, true);
                            }
                            true
                        }
                        _ => false, // the controller acknowledges a read byte
                    };
                }
                9 => {
                    bit = 0;
                    low = false;
                    if mode == Mode::Read {
                        if acked {
                            // After the address or the controller's ACK: the next byte.
                            shift = memory.borrow()[usize::from(counter)];
                            counter = counter.wrapping_add(1);
                            low = shift & 0x80 == 0;
                            acked = false;
                        } else {
                            mode = Mode::Idle;
                        }
                    }
                }
                _ => {
                    if mode == Mode::Read {
                        shift <<= 1;
                        low = shift & 0x80 == 0;
                    }
                }
            }
        }
        let sda = chip.uio_oe & 1 == 0 && !low;
        (last_sda, last_scl) = (sda, scl);
        chip.uio_in = chip.uio_in & !3 | u8::from(sda) | u8::from(scl) << 1;
    }
}

/// 3. I2C EEPROM: `i2c::controller` writes and reads an M24C02 (byte
/// write, ACK polling while it is busy, page write, random, sequential and
/// current-address reads); sigrok's `eeprom24xx` names each operation.
#[test]
fn eeprom_24xx() -> TestResult {
    use programs::i2c;
    const W: u8 = 0x50 << 1;
    const R: u8 = W | 1;
    let memory = Rc::new(RefCell::new([0xFFu8; 256]));
    let controller = i2c::controller(4);
    with_chip(|mut h| {
        h.load(&controller);
        let bus = Pins { set_base: 0, out_base: 0, in_base: 0, jmp_pin: 0, ..Pins::default() };
        // 5 clocks a step, about 100 a bit: 100 kHz at 10 Msamples/s.
        h.configure(0, &controller, SmSetup { clkdiv: 4, pins: bus });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        h.external = Some(Box::new(m24c02(memory.clone(), 4000)));
        let lines = capture(&mut h, vec![Box::new(|c: &Chip<'_>| c.uio_in & 1 == 1), Box::new(|c: &Chip<'_>| c.uio_in & 2 != 0)]);
        h.enable(1);
        // Runs the controller words; returns what came back, one per byte.
        let run = |h: &mut Harness<'_>, words: &[u32]| {
            let mut got = Vec::new();
            feed(h, 0, words, |h| drain(h, 0, &mut got));
            while got.len() < words.len() {
                h.ticks(200);
                drain(h, 0, &mut got);
            }
            got
        };
        let acked = |got: &[u32]| got.iter().all(|w| w & 1 == 0);
        let read_bytes = |got: &[u32]| got.iter().map(|w| (w >> 1) as u8).collect::<Vec<_>>();
        // Polls until the EEPROM acknowledges its address again.
        let poll = |h: &mut Harness<'_>| {
            let mut polls = 0;
            while run(h, &[i2c::write(true, W, true)])[0] & 1 == 1 {
                polls += 1;
            }
            polls
        };

        let got = run(&mut h, &[i2c::write(true, W, false), i2c::write(false, 0x10, false), i2c::write(false, 0x5A, true)]);
        assert!(acked(&got), "byte write acknowledged");
        let mut polls = vec![poll(&mut h)];
        assert!(polls[0] > 0, "busy after the write");
        let page = [0x11u8, 0x22, 0x33, 0x44];
        let mut words = vec![i2c::write(true, W, false), i2c::write(false, 0x2E, false)];
        words.extend(page.iter().enumerate().map(|(i, &b)| i2c::write(false, b, i == 3)));
        assert!(acked(&run(&mut h, &words)), "page write acknowledged");
        polls.push(poll(&mut h));
        // 0x2E, 0x2F, then wrapped to 0x20, 0x21 inside the page.
        assert_eq!(memory.borrow()[0x2E..0x30], [0x11, 0x22]);
        assert_eq!(memory.borrow()[0x20..0x22], [0x33, 0x44]);

        let got = run(&mut h, &[i2c::write(true, W, false), i2c::write(false, 0x10, false), i2c::write(true, R, false), i2c::read(true, true)]);
        assert_eq!(read_bytes(&got[3..]), [0x5A], "random read");
        let mut words = vec![i2c::write(true, W, false), i2c::write(false, 0x2E, false), i2c::write(true, R, false)];
        words.extend((0..3).map(|i| i2c::read(i == 2, i == 2)));
        let got = run(&mut h, &words);
        assert_eq!(read_bytes(&got[3..]), [0x11, 0x22, 0xFF], "sequential read runs on past the page");
        let got = run(&mut h, &[i2c::write(true, R, false), i2c::read(true, true)]);
        assert_eq!(read_bytes(&got[1..]), [0xFF], "current address read at 0x31");
        h.ticks(400);

        // The decoder shows each unanswered poll as "no reply" and the
        // answered one, which the controller ends with STOP, as aborted. It
        // also warns that the page write crossed into the next page: the
        // chip wraps inside the page instead, as the asserts above check.
        let text = sigrok("eeprom24xx", &lines.borrow(), 10_000_000, "i2c:sda=0:scl=1,eeprom24xx:chip=st_m24c02", "eeprom24xx=ops:warnings");
        let mut expected = vec!["Byte write (addr=10, 1 byte): 5A"];
        let polling = |n: usize| [vec!["Warning: No reply from slave!"; n], vec!["Warning: Slave replied, but master aborted!"]].concat();
        expected.extend(polling(polls[0]));
        expected.extend(["Page write (addr=2E, 4 bytes): 11 22 33 44", "Warning: Page write crossed page boundary from page 2 to 3!"]);
        expected.extend(polling(polls[1]));
        expected.extend([
            "Random access read (addr=10, 1 byte): 5A",
            "Sequential random read (addr=2E, 3 bytes): 11 22 FF",
            "Current address read: FF",
        ]);
        assert_eq!(text, expected);
    })
}

/// CRC-8 of 1-Wire (polynomial 0x31 reflected).
fn crc8_maxim(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |mut crc, &b| {
        crc ^= b;
        for _ in 0..8 {
            crc = if crc & 1 == 1 { crc >> 1 ^ 0x8C } else { crc >> 1 };
        }
        crc
    })
}

/// A DS28EA00 thermometer on the 1-Wire bus (GPIO 4, open drain with a
/// pull-up; `us` clocks a microsecond). It answers a reset with a presence
/// pulse, then takes a ROM command (Read ROM, Match ROM, Skip ROM) and a
/// function: Convert T (read slots give 0 for `convert_slots` slots, then
/// 1), Read Scratchpad (9 bytes with CRC), Write Scratchpad (TH, TL,
/// configuration), Read Power Mode (1: external supply). A device sends a 0
/// by holding the bus low 30 us after the controller's falling edge.
fn ds28ea00(rom: [u8; 8], us: u64, convert_slots: u32) -> impl FnMut(&mut Chip<'_>, u64) {
    #[derive(Clone, Copy, PartialEq)]
    enum Phase {
        Idle,
        Rom,
        Match(usize, bool),
        Function,
        Convert(u32),
        WriteScratchpad(usize),
        PowerMode,
    }
    let (mut phase, mut fell, mut was_low, mut sending) = (Phase::Idle, 0u64, false, false);
    let (mut hold_until, mut presence) = (0u64, (0u64, 0u64));
    let (mut rx, mut rx_bits) = (0u8, 0u8);
    let mut tx = std::collections::VecDeque::<bool>::new();
    // Temperature 25.0625 °C, TH, TL, configuration (12 bits).
    let mut scratchpad = [0x91u8, 0x01, 0x55, 0x00, 0x7F, 0xFF, 0x0C, 0x10];
    let queue = |tx: &mut std::collections::VecDeque<bool>, bytes: &[u8]| {
        tx.extend(bytes.iter().flat_map(|&b| (0..8).map(move |i| b >> i & 1 == 1)));
    };
    move |chip, cycle| {
        let low = chip.uio_oe & 1 << 4 != 0;
        if low && !was_low {
            fell = cycle;
            // The bit this device puts in the slot, if any.
            let bit = match tx.pop_front() {
                Some(bit) => Some(bit),
                None => match phase {
                    Phase::Convert(0) | Phase::PowerMode => Some(true),
                    Phase::Convert(n) => {
                        phase = Phase::Convert(n - 1);
                        Some(false)
                    }
                    _ => None,
                },
            };
            sending = bit.is_some();
            if bit == Some(false) {
                hold_until = cycle + 30 * us;
            }
        } else if !low && was_low {
            let width = cycle - fell;
            if width >= 480 * us {
                presence = (cycle + 30 * us, cycle + 150 * us);
                (phase, rx_bits, sending) = (Phase::Rom, 0, false);
                tx.clear();
            } else if !sending && phase != Phase::Idle {
                rx = rx >> 1 | u8::from(width < 15 * us) << 7;
                rx_bits += 1;
                if rx_bits == 8 {
                    rx_bits = 0;
                    phase = match (phase, rx) {
                        (Phase::Rom, 0x33) => {
                            queue(&mut tx, &rom);
                            Phase::Function
                        }
                        (Phase::Rom, 0x55) => Phase::Match(0, true),
                        (Phase::Rom, 0xCC) => Phase::Function,
                        (Phase::Match(i, ok), b) => {
                            let ok = ok && b == rom[i];
                            match (i, ok) {
                                (7, true) => Phase::Function,
                                (7, false) => Phase::Idle,
                                _ => Phase::Match(i + 1, ok),
                            }
                        }
                        (Phase::Function, 0x44) => Phase::Convert(convert_slots),
                        (Phase::Function, 0xBE) => {
                            let mut bytes = scratchpad.to_vec();
                            bytes.push(crc8_maxim(&scratchpad));
                            queue(&mut tx, &bytes);
                            Phase::Idle
                        }
                        (Phase::Function, 0x4E) => Phase::WriteScratchpad(2),
                        (Phase::Function, 0xB4) => Phase::PowerMode,
                        (Phase::WriteScratchpad(i), b) => {
                            scratchpad[i] = b;
                            if i == 4 { Phase::Idle } else { Phase::WriteScratchpad(i + 1) }
                        }
                        _ => Phase::Idle,
                    };
                }
            }
        }
        was_low = low;
        let pulled = cycle < hold_until || (presence.0..presence.1).contains(&cycle);
        let bus = !(low || pulled);
        chip.uio_in = (chip.uio_in & !(1 << 4)) | u8::from(bus) << 4;
    }
}

/// 1. DS28EA00: `onewire::controller` reads the ROM, starts a temperature
/// conversion on the device it addresses and polls it, writes the alarm
/// and configuration bytes, reads the scratchpad back and the power mode;
/// sigrok's `ds28ea00` decoder (over `onewire_link` and
/// `onewire_network`) names every command and byte.
#[test]
fn ds28ea00_thermometer() -> TestResult {
    use programs::onewire;
    // 2 clocks a step instead of 1 us: 2 Msamples/s.
    const US: u64 = 2;
    let mut rom = [0x42, 0x1D, 0x7A, 0x52, 0x00, 0x00, 0x00, 0];
    rom[7] = crc8_maxim(&rom[..7]);
    let program = onewire::controller();
    with_chip(|mut h| {
        h.external = Some(Box::new(ds28ea00(rom, US, 12)));
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { set_base: 4, out_base: 4, in_base: 4, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let line = capture(&mut h, vec![Box::new(|chip: &Chip<'_>| chip.uio_in >> 4 & 1 == 1)]);
        h.enable(1);
        let read = |n: usize| vec![onewire::byte(0xFF); n];
        let matched = || [vec![onewire::reset(), onewire::byte(0x55)], rom.iter().map(|&b| onewire::byte(b)).collect()].concat();
        let transactions = [
            [vec![onewire::reset(), onewire::byte(0x33)], read(8)].concat(),
            [matched(), vec![onewire::byte(0x44)], read(3)].concat(),
            [matched(), vec![onewire::byte(0x4E), onewire::byte(0x4B), onewire::byte(0x46), onewire::byte(0x1F)]].concat(),
            [matched(), vec![onewire::byte(0xBE)], read(9)].concat(),
            [matched(), vec![onewire::byte(0xB4)], read(1)].concat(),
            // Skip ROM works on the chip, but the decoder only follows a
            // function command after a ROM code (Read or Match ROM).
            [vec![onewire::reset(), onewire::byte(0xCC), onewire::byte(0xB4)], read(1)].concat(),
        ];
        let mut replies = Vec::new();
        for words in &transactions {
            let mut got = Vec::new();
            feed(&mut h, 0, words, |h| drain(h, 0, &mut got));
            while got.len() < words.len() {
                h.ticks(2000);
                drain(&mut h, 0, &mut got);
            }
            replies.push(got.iter().map(|&w| w as u8).collect::<Vec<_>>());
        }
        h.ticks(1000);
        assert!(replies.iter().all(|r| r[0] == 0), "presence after every reset");
        assert_eq!(replies[0][2..], rom, "Read ROM");
        assert_eq!(replies[1][11..], [0x00, 0xF0, 0xFF], "conversion: 12 busy slots, then done");
        let scratchpad = [0x91, 0x01, 0x4B, 0x46, 0x1F, 0xFF, 0x0C, 0x10];
        assert_eq!(replies[3][11..19], scratchpad);
        assert_eq!(replies[3][19], crc8_maxim(&scratchpad), "scratchpad CRC");
        assert_eq!(replies[4][11], 0xFF, "external supply");
        assert_eq!(replies[5][3], 0xFF, "Skip ROM");

        let text = sigrok("ds28ea00", &line.borrow(), 2_000_000, "onewire_link:owr=0,onewire_network,ds28ea00", "ds28ea00");
        let code = u64::from_le_bytes(rom);
        let selected = || vec!["Reset/presence: true".to_string(), format!("ROM: 0x{code:016x}")];
        let function = |c: &str| format!("Function command: {c}");
        let mut expected = selected();
        expected.extend(selected());
        expected.push(function("0x44 'Convert temperature'"));
        expected.extend(["0x00", "0xf0", "0xff"].map(|s| format!("Temperature conversion status: {s}")));
        expected.extend(selected());
        expected.push(function("0x4e 'Write scratchpad'"));
        expected.extend(["0x4b", "0x46", "0x1f"].map(|s| format!("TODO 'WRITE SCRATCHPAD': {s}")));
        expected.extend(selected());
        expected.push(function("0xbe 'Read scratchpad'"));
        expected.extend(replies[3][11..].iter().map(|b| format!("Scratchpad data: 0x{b:02x}")));
        expected.extend(selected());
        expected.push(function("0xb4 'Read power mode'"));
        expected.push("TODO 'READ POWER MODE': 0xff".into());
        expected.push("Reset/presence: true".into());
        assert_eq!(text, expected);
    })
}
