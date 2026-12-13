//! Synchronous buses: SPI, I2C and relatives: the programs of this family in
//! [docs/programs.md](../../docs/programs.md), on the whole chip.

use crate::common::*;
use std::collections::VecDeque;

/// What happened on an I2C bus, decoded from its two lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum I2cEvent {
    Start,
    Stop,
    /// A byte and its ACK bit (true when acknowledged, SDA low).
    Byte(u8, bool),
}

/// Decodes the START and STOP conditions and the 9-bit groups from levels
/// of (SDA, SCL), one pair per clock.
fn i2c_decode(trace: &[(bool, bool)]) -> Vec<I2cEvent> {
    let mut events = Vec::new();
    let mut bits: Vec<bool> = Vec::new();
    for w in trace.windows(2) {
        let ((sda0, scl0), (sda1, scl1)) = (w[0], w[1]);
        if scl0 && scl1 && sda0 && !sda1 {
            events.push(I2cEvent::Start);
            bits.clear();
        } else if scl0 && scl1 && !sda0 && sda1 {
            // The rising edge of SCL before a STOP looks like a first bit.
            assert_eq!(bits.len(), 1, "STOP inside a byte");
            bits.clear();
            events.push(I2cEvent::Stop);
        } else if !scl0 && scl1 {
            bits.push(sda1);
            if bits.len() == 9 {
                let byte = bits[..8].iter().fold(0u8, |b, &bit| b << 1 | u8::from(bit));
                events.push(I2cEvent::Byte(byte, !bits[8]));
                bits.clear();
            }
        }
    }
    events
}

/// An SPI mode 0 master on the target's pins: MOSI, SCK and CS on GPIO
/// inputs 8 to 10 (`ui[5:3]`), MISO read from GPIO 0, pulled up when no
/// one drives it. Each transfer is a CS level for the whole transfer
/// (`selected`: CS low) and bytes; SCK has `half` clocks per phase.
fn spi_target_run(half: usize) -> TestResult {
    use ferisc::programs::spi;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = new_chip(&runtime)?;
    let (target, select) = (spi::target(8), spi::select());
    h.load_into(0b01, &target);
    h.load_into(0b10, &select);
    h.configure(0, &target, SmSetup { clkdiv: 0, pins: Pins { in_base: 8, out_base: 0, jmp_pin: 10, ..Pins::default() } });
    h.configure(1, &select, SmSetup { clkdiv: 0, pins: Pins { in_base: 10, set_base: 0, ..Pins::default() } });
    // The frames to send, queued before the transfers.
    for byte in [0xA5u32, 0x3C, 0x99] {
        h.write(reg::txf(0), byte << 24);
    }
    // (selected, MOSI bytes): ours, another target's, ours again.
    let transfers: [(bool, &[u8]); 3] = [(true, &[0x12, 0x34]), (false, &[0xDE, 0xAD, 0xBE]), (true, &[0x56, 0x78, 0x9A])];
    // The pins at each clock: (MOSI, SCK, CS), and the clocks where the
    // master samples MISO (its rising SCK edges).
    let mut wave: Vec<(bool, bool, bool)> = vec![(false, false, true); 4 * half];
    let mut samples_at = Vec::new();
    for (selected, bytes) in transfers {
        let cs = !selected;
        wave.extend(std::iter::repeat_n((false, false, cs), 2 * half));
        for &byte in bytes {
            for bit in (0..8).rev().map(|i| byte >> i & 1 == 1) {
                wave.extend(std::iter::repeat_n((bit, false, cs), half));
                samples_at.push((wave.len(), selected));
                wave.extend(std::iter::repeat_n((bit, true, cs), half));
            }
        }
        wave.extend(std::iter::repeat_n((false, false, cs), 2 * half));
        wave.extend(std::iter::repeat_n((false, false, true), 4 * half));
    }
    let length = wave.len();
    let miso = Rc::new(RefCell::new(Vec::new()));
    let sink = miso.clone();
    // The master starts once the state machines run.
    let origin = Rc::new(std::cell::Cell::new(None::<u64>));
    let start = origin.clone();
    h.external = Some(Box::new(move |chip, cycle| {
        let Some(origin) = start.get() else {
            chip.ui_in |= 1 << 5; // CS high
            return;
        };
        let t = (cycle - origin) as usize;
        let (mosi, sck, cs) = wave.get(t).copied().unwrap_or((false, false, true));
        chip.ui_in = (chip.ui_in & !0b11_1000) | u8::from(mosi) << 3 | u8::from(sck) << 4 | u8::from(cs) << 5;
        let driven = chip.uio_oe & 1 == 1;
        let level = !driven || chip.uio_out & 1 == 1;
        sink.borrow_mut().push((level, driven, cs));
    }));
    // MISO as the master reads it: pulled up when the target lets go.
    let miso_line: Probe = Box::new(|chip| chip.uio_oe & 1 == 0 || chip.uio_out & 1 == 1);
    let pins = capture(&mut h, vec![input(0), input(1), input(2), miso_line]);
    h.enable(0b11);
    origin.set(Some(h.cycle));
    h.ticks(length + 10);
    let miso = miso.borrow().clone();
    // MISO is driven while CS is low only, a few clocks late (the input
    // synchroniser and `select`).
    for (t, &(_, driven, cs)) in miso.iter().enumerate().skip(8) {
        if miso[t - 8..t].iter().all(|m| m.2 == cs) {
            assert_eq!(driven, !cs, "clock {t}: MISO driven while CS is low only");
        }
    }
    let mut got = Vec::new();
    for chunk in samples_at.chunks(8) {
        let selected = chunk[0].1;
        let byte = chunk.iter().fold(0u8, |b, &(t, _)| b << 1 | u8::from(miso[t].0));
        if selected {
            got.push(byte);
        }
    }
    assert_eq!(got, [0xA5, 0x3C, 0x99, 0xFF, 0xFF], "MISO, half period {half}");
    let received: Vec<u32> = (0..5).map(|_| h.read(reg::rxf(0))).collect();
    assert_eq!(received, [0x12, 0x34, 0x56, 0x78, 0x9A], "MOSI, half period {half}");
    assert_eq!(h.read(reg::FSTAT) >> 8 & 1, 1, "nothing more: the other target's bytes were ignored");
    // sigrok reads the same transfers: MISO only while CS is low.
    let got = sigrok(&format!("spi_target_{half}"), &pins.borrow(), 60_000_000, "spi:mosi=0:clk=1:cs=2:miso=3", "spi=mosi-data:miso-data");
    let pairs = ["A5", "12", "3C", "34", "99", "56", "FF", "78", "FF", "9A"];
    assert_eq!(got, pairs, "sigrok (MISO, MOSI), half period {half}");
    Ok(())
}

/// A clause 22 PHY at address `addr` with 32 registers, on MDIO (GPIO 0,
/// pull-up, open drain) and MDC (GPIO 8): reads MDIO on each rising edge of
/// MDC and drives its answer after it. Returns the frames it saw, as
/// (opcode, phy, register, data).
#[allow(clippy::type_complexity)]
fn mdio_phy(addr: u8, regs: Rc<RefCell<[u16; 32]>>, seen: Rc<RefCell<Vec<(u8, u8, u8, u16)>>>) -> impl FnMut(&mut Chip<'_>, u64) {
    let (mut mdc, mut ones, mut bits) = (false, 0usize, None::<Vec<bool>>);
    let mut drive_out: Option<bool> = None;
    let mut answer: Vec<bool> = Vec::new();
    move |chip, _| {
        let controller_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
        let line = !controller_low && drive_out != Some(false);
        let clk = out_pin(chip, 0);
        if clk && !mdc {
            match bits.as_mut() {
                None => {
                    if line {
                        ones += 1;
                    } else if ones >= 32 {
                        bits = Some(vec![false]);
                    } else {
                        ones = 0;
                    }
                }
                Some(b) => {
                    b.push(line);
                    let field = |b: &[bool], from: usize, n: usize| b[from..from + n].iter().fold(0u32, |v, &x| v << 1 | u32::from(x));
                    let n = b.len();
                    if n == 14 {
                        let (op, phy, reg) = (field(b, 2, 2), field(b, 4, 5), field(b, 9, 5));
                        if op == 0b10 && phy == u32::from(addr) {
                            let value = regs.borrow()[reg as usize];
                            // Turnaround: released, then 0; then the data.
                            answer = std::iter::once(false).chain((0..16).rev().map(|i| value >> i & 1 == 1)).collect();
                            answer.reverse();
                        }
                    }
                    if n >= 15 {
                        drive_out = answer.pop();
                    }
                    if n == 32 {
                        let (op, phy, reg, data) = (field(b, 2, 2), field(b, 4, 5), field(b, 9, 5), field(b, 16, 16));
                        if op == 0b01 && phy == u32::from(addr) {
                            regs.borrow_mut()[reg as usize] = data as u16;
                        }
                        seen.borrow_mut().push((op as u8, phy as u8, reg as u8, data as u16));
                        bits = None;
                        ones = 0;
                        drive_out = None;
                    }
                }
            }
        }
        mdc = clk;
        let line = !controller_low && drive_out != Some(false);
        chip.uio_in = (chip.uio_in & !1) | u8::from(line);
    }
}

/// An SPI device in `mode` with 16-bit frames on MOSI GPIO 8, SCK GPIO 9,
/// MISO input GPIO 8: answers `replies`, records what it receives.
fn spi_device(mode: u8, replies: Vec<u16>, got: Rc<RefCell<Vec<u16>>>) -> impl FnMut(&mut Chip<'_>, u64) {
    let cpol = mode >> 1 == 1;
    let cpha = mode & 1 == 1;
    let (mut sck, mut outs, mut samples) = (cpol, 0usize, 0usize);
    let mut word = 0u16;
    // Selected once SCK idles (it starts low on reset).
    let mut selected = false;
    move |chip, _| {
        let now = out_pin(chip, 1);
        if !selected {
            selected = now == cpol;
            sck = now;
        }
        if selected && now != sck {
            let leading = sck == cpol;
            // CPHA 0: read on the leading edge, shift on the trailing one.
            if leading != cpha {
                word = word << 1 | u16::from(out_pin(chip, 0));
                samples += 1;
                if samples % 16 == 0 {
                    got.borrow_mut().push(word);
                }
            } else {
                outs += 1;
            }
        }
        sck = now;
        let index = if cpha { outs.wrapping_sub(1) } else { outs };
        let bit = replies.get(index / 16).is_some_and(|r| r >> (15 - index % 16) & 1 == 1);
        drive(chip, 0, bit);
    }
}

/// An SMBus device at `address` (GPIO 0 SDA, GPIO 1 SCL, open drain): its
/// register file answers Read Word with PEC, Write Word transactions are
/// recorded.
fn smbus_device(address: u8, regs: [[u8; 2]; 4], writes: Rc<RefCell<Vec<Vec<u8>>>>) -> impl FnMut(&mut Chip<'_>, u64) {
    use programs::smbus;
    let (mut sda, mut scl) = (true, true);
    let (mut index, mut byte, mut bytes) = (0usize, 0u8, Vec::<u8>::new());
    let (mut active, mut sending, mut tx) = (false, false, Vec::<u8>::new());
    let mut drive_low = false;
    let mut regs = regs;
    move |chip, _| {
        let driven = |n: u8| chip.uio_oe >> n & 1 == 1 && chip.uio_out >> n & 1 == 0;
        let (d, c) = (!driven(0) && !drive_low, !driven(1));
        if c && scl && d != sda {
            if !d {
                // (Repeated) start.
                active = true;
                sending = false;
                index = 0;
                if bytes.first().is_some_and(|&a| a >> 1 != address) {
                    bytes.clear();
                }
            } else {
                // Stop: a write transaction ends.
                if active && bytes.len() >= 2 && bytes[0] & 1 == 0 && bytes[0] >> 1 == address {
                    let cmd = bytes[1] as usize & 3;
                    if bytes.len() == 5 && smbus::pec(&bytes[..4]) == bytes[4] {
                        regs[cmd] = [bytes[2], bytes[3]];
                    }
                    writes.borrow_mut().push(bytes.clone());
                }
                bytes.clear();
                active = false;
            }
        }
        if active && c && !scl {
            // Rising edge of SCL: a bit.
            if index < 8 && !sending {
                byte = byte << 1 | u8::from(d);
            }
            index += 1;
            if index == 8 && !sending {
                bytes.push(byte);
            }
        }
        if active && !c && scl {
            // Falling edge: what the device drives next.
            drive_low = false;
            if index == 8 {
                let ours = bytes.first().is_some_and(|&a| a >> 1 == address);
                if !sending && ours {
                    drive_low = true; // ACK
                    if bytes.len() == 3 && bytes[2] & 1 == 1 {
                        // Read Word: the register's two bytes and the PEC.
                        let r = regs[bytes[1] as usize & 3];
                        let mut all = bytes.clone();
                        all.extend_from_slice(&r);
                        tx = vec![r[0], r[1], smbus::pec(&all)];
                        tx.reverse();
                    }
                }
            } else if index == 9 {
                index = 0;
                if !tx.is_empty() && (sending || bytes.len() == 3) && (!sending || !d) {
                    sending = true;
                    byte = tx.pop().unwrap();
                } else if sending {
                    sending = false;
                }
            }
            if sending && index < 8 {
                drive_low = byte >> (7 - index) & 1 == 0;
            }
        }
        sda = !driven(0) && !drive_low;
        scl = c;
        chip.uio_in = (chip.uio_in & !3) | u8::from(sda) | u8::from(scl) << 1;
    }
}

/// A 93C46 in 16-bit organisation (read only): DI sampled on rising SK, DO
/// changes on rising SK; the start bit begins a command.
fn eeprom_93c46(memory: [u16; 64]) -> impl FnMut(&mut Chip<'_>, u64) {
    let (mut sk, mut bits, mut command, mut dout) = (false, 0usize, 0u32, true);
    move |chip, _| {
        let now = out_pin(chip, 1);
        if now && !sk {
            let di = out_pin(chip, 0);
            if bits == 0 && !di {
                // Leading zeros before the start bit.
            } else {
                bits += 1;
                if bits <= 9 {
                    command = command << 1 | u32::from(di);
                }
                if bits == 9 {
                    dout = false; // the dummy 0
                } else if bits > 9 && command >> 6 == 0b110 {
                    let data = memory[(command & 63) as usize];
                    let n = bits - 10;
                    dout = n < 16 && data >> (15 - n) & 1 == 1;
                    if n == 16 {
                        bits = 0;
                        command = 0;
                        dout = true;
                    }
                }
            }
        }
        sk = now;
        drive(chip, 0, dout);
    }
}

/// The controller on SM0 (SDA GPIO 0, SCL GPIO 1) and a target on SM1 with
/// its START/STOP monitor on SM3 (SDA GPIO 2, SCL GPIO 3), wired to one bus
/// with pull-ups. An external device stretches the clock after every ACK
/// bit.
#[test]
fn i2c_controller_and_target_share_a_bus() -> TestResult {
    use I2cEvent::{Byte, Start, Stop};
    use ferisc::programs::i2c;
    const ADDRESS: u8 = 0x42;
    const STRETCH: u64 = 400;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    let mut h = Harness::new(chip);
    let trace = Rc::new(RefCell::new(Vec::<(bool, bool)>::new()));
    let sink = trace.clone();
    // The stretching device counts SCL falling edges since the last START.
    let (mut edges, mut held_until, mut last) = (0u32, 0u64, (true, true));
    h.external = Some(Box::new(move |chip, cycle| {
        let (out, oe) = (chip.uio_out, chip.uio_oe);
        assert_eq!(out & oe & 0x0F, 0, "an open-drain line driven high");
        let sda = oe & 0b0101 == 0;
        let mut scl = oe & 0b1010 == 0;
        if !scl && last.1 {
            edges += 1;
            if edges % 9 == 0 {
                held_until = cycle + STRETCH;
            }
        }
        if cycle < held_until {
            scl = false;
        }
        if scl && last.1 && sda != last.0 && !sda {
            edges = 0; // START: the next falling edge starts a byte
        }
        last = (sda, scl);
        sink.borrow_mut().push((sda, scl));
        let lines = u8::from(sda) | u8::from(scl) << 1;
        chip.uio_in = lines | lines << 2;
    }));

    let controller = i2c::controller(4);
    let (monitor, target) = (i2c::monitor(0, 2), i2c::target(ADDRESS, 0));
    h.load_into(0b0001, &controller);
    h.load_into(0b0010, &target);
    h.load_into(0b1000, &monitor);
    let bus = |sda: u8| Pins {
        set_base: sda,
        out_base: sda,
        in_base: sda,
        jmp_pin: sda,
        ..Pins::default()
    };
    // 5 clocks per step: a bit is 100 clocks.
    h.configure(
        0,
        &controller,
        SmSetup {
            clkdiv: 4,
            pins: bus(0),
        },
    );
    h.configure(
        1,
        &target,
        SmSetup {
            clkdiv: 0,
            pins: bus(2),
        },
    );
    h.configure(
        3,
        &monitor,
        SmSetup {
            clkdiv: 0,
            pins: Pins {
                in_base: 2,
                jmp_pin: 3,
                ..Pins::default()
            },
        },
    );
    for sm in 0..2 {
        h.exec(sm, instr!(set(pins, 0)));
        h.exec(sm, instr!(set(pindirs, 0)));
    }
    h.enable(0b1011);
    h.ticks(100);

    let run = |h: &mut Harness<'_>, words: &[u32]| -> Vec<u32> {
        for &w in words {
            h.write(reg::txf(0), w);
        }
        h.ticks(words.len() * 1500 + 1000);
        (0..words.len()).map(|_| h.read(reg::rxf(0))).collect()
    };
    let decoded = |trace: &Rc<RefCell<Vec<(bool, bool)>>>| {
        if std::env::var("I2C_DUMP").is_ok() {
            let t = trace.borrow();
            for i in 1..t.len() {
                if t[i] != t[i - 1] {
                    eprintln!("{i}: sda {} scl {}", t[i].0 as u8, t[i].1 as u8);
                }
            }
        }
        let events = i2c_decode(&trace.borrow());
        trace.borrow_mut().clear();
        events
    };
    let w = ADDRESS << 1;

    // A write of two bytes.
    let replies = run(
        &mut h,
        &[
            i2c::write(true, w, false),
            i2c::write(false, 0x10, false),
            i2c::write(false, 0xA5, true),
        ],
    );
    assert_eq!(
        replies,
        [u32::from(w) << 1, 0x10 << 1, 0xA5 << 1],
        "all acknowledged, bytes read back"
    );
    assert_eq!(
        decoded(&trace),
        [
            Start,
            Byte(w, true),
            Byte(0x10, true),
            Byte(0xA5, true),
            Stop
        ]
    );
    assert_eq!(
        [h.read(reg::rxf(1)), h.read(reg::rxf(1))],
        [0x10, 0xA5],
        "the target got the bytes"
    );
    assert_eq!(h.read(reg::FSTAT) >> 8 & 0b10, 0b10, "and nothing more");
    assert_eq!(h.read(reg::IRQ), 1 << 2, "STOP flag");
    h.write(reg::IRQ, 1 << 2);

    // Another address: nobody acknowledges.
    let replies = run(&mut h, &[i2c::write(true, 0x23 << 1, true)]);
    assert_eq!(replies, [(0x23 << 2) | 1]);
    assert_eq!(decoded(&trace), [Start, Byte(0x23 << 1, false), Stop]);
    assert_eq!(
        h.read(reg::FSTAT) >> 8 & 0b10,
        0b10,
        "the target took nothing"
    );

    // A register read: write the register number, repeated START, read
    // three bytes.
    for byte in [0x3C, 0xC3, 0x00] {
        h.write(reg::txf(1), byte);
    }
    let replies = run(
        &mut h,
        &[
            i2c::write(true, w, false),
            i2c::write(false, 0x05, false),
            i2c::write(true, w | 1, false),
            i2c::read(false, false),
            i2c::read(false, false),
            i2c::read(true, true),
        ],
    );
    assert_eq!(
        replies,
        [
            u32::from(w) << 1,
            0x05 << 1,
            u32::from(w | 1) << 1,
            0x3C << 1,
            0xC3 << 1,
            1
        ]
    );
    assert_eq!(
        decoded(&trace),
        [
            Start,
            Byte(w, true),
            Byte(0x05, true),
            Start,
            Byte(w | 1, true),
            Byte(0x3C, true),
            Byte(0xC3, true),
            Byte(0x00, false),
            Stop
        ]
    );
    assert_eq!(h.read(reg::rxf(1)), 0x05);
    assert_eq!(
        h.read(reg::FSTAT) >> 8 & 0b10,
        0b10,
        "the target took nothing more"
    );
    assert_eq!(
        h.read(reg::FSTAT) >> 24 & 0b10,
        0b10,
        "and sent every queued byte"
    );

    // Back to back: the target still follows.
    let replies = run(
        &mut h,
        &[i2c::write(true, w, false), i2c::write(false, 0x77, true)],
    );
    assert_eq!(replies, [u32::from(w) << 1, 0x77 << 1]);
    assert_eq!(h.read(reg::rxf(1)), 0x77);
    Ok(())
}

#[test]
fn spi_target() -> TestResult {
    // SCK at clk / 16 and clk / 12.
    spi_target_run(8)?;
    spi_target_run(6)
}

#[test]
fn mdio_register_access() -> TestResult {
    use programs::mdio;
    let program = mdio::controller(3);
    let regs = Rc::new(RefCell::new([0u16; 32]));
    regs.borrow_mut()[2] = 0x0022; // PHY identifier 1
    regs.borrow_mut()[3] = 0x1622;
    let seen = Rc::new(RefCell::new(Vec::new()));
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.external = Some(Box::new(mdio_phy(1, regs.clone(), seen.clone())));
        let mdc = record(&mut h, |chip| out_pin(chip, 0));
        h.enable(1);
        let frames = [mdio::read(1, 2), mdio::read(1, 3), mdio::write(1, 4, 0x01E1), mdio::read(1, 4), mdio::read(7, 2)];
        for &w in &frames {
            h.write(reg::txf(0), w);
        }
        h.ticks(frames.len() * 64 * 12 + 200);
        let words = read_words(&mut h, 0, frames.len());
        let got: Vec<Option<u16>> = words.iter().map(|&w| mdio::result(w)).collect();
        assert_eq!(got[..2], [Some(0x0022), Some(0x1622)], "PHY identifier");
        assert_eq!(got[3], Some(0x01E1), "the register written");
        assert_eq!(got[4], None, "no PHY at address 7");
        assert_eq!(regs.borrow()[4], 0x01E1);
        assert_eq!(seen.borrow().len(), frames.len());
        assert_eq!(seen.borrow()[2], (0b01, 1, 4, 0x01E1), "write frame");
        // MDC: 64 periods of 6 steps per frame, 3 high, 3 low.
        let r = runs(&mdc.borrow());
        let highs = r.iter().filter(|x| x.0).count();
        assert_eq!(highs, 64 * frames.len());
        assert!(r[1..r.len() - 1].iter().filter(|x| x.0).all(|x| x.1 >= 6), "MDC high for 3 steps or more");
        // Clause 45 frames: start 00.
        assert_eq!(!mdio::c45_address(2, 1, 0x1234) >> 28, 0b0000);
        assert_eq!(!mdio::c45_read(2, 1) >> 28, 0b0011);
    })
}

#[test]
fn spi_master_all_modes() -> TestResult {
    use programs::spi;
    let sent = [0xA5C3u16, 0x0F0F, 0x8001];
    let replies = vec![0x1234u16, 0xBEEF, 0x7FFE];
    for mode in 0..4u8 {
        let program = spi::master_mode(mode, 3, 2, 16);
        let got = Rc::new(RefCell::new(Vec::new()));
        with_chip(|mut h| {
            h.load(&program);
            let pins = Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() };
            h.configure(0, &program, SmSetup { clkdiv: 1, pins });
            h.external = Some(Box::new(spi_device(mode, replies.clone(), got.clone())));
            let sck = record(&mut h, |chip| out_pin(chip, 1));
            h.enable(1);
            for &w in &sent {
                h.write(reg::txf(0), u32::from(w) << 16);
            }
            h.ticks(3 * 16 * 10 + 200);
            assert_eq!(*got.borrow(), sent, "mode {mode}: MOSI");
            let words: Vec<u16> = read_words(&mut h, 0, 3).iter().map(|&w| w as u16).collect();
            assert_eq!(words, replies, "mode {mode}: MISO");
            let s = sck.borrow();
            let idle = mode >> 1 == 1;
            // SCK is low from reset until the state machine runs.
            assert!(s[s.len() - 10..].iter().all(|&x| x == idle), "mode {mode}: SCK idle");
            let r = runs(&s);
            let from = r.iter().position(|x| x.0 == idle).unwrap();
            let active: Vec<usize> = r[from..].iter().filter(|x| x.0 != idle).map(|x| x.1).collect();
            assert_eq!(active.len(), 48);
            assert!(active.iter().all(|&n| n == 4), "mode {mode}: SCK active for 2 steps");
        })?;
    }
    Ok(())
}

#[test]
fn tm1637_display() -> TestResult {
    use programs::{i2c, tm1637};
    // DIO GPIO 0, CLK GPIO 1, open drain; the TM1637 acknowledges every
    // byte. Decoded: commands of bytes, LSB first.
    let program = i2c::controller(2);
    let commands = Rc::new(RefCell::new(Vec::<Vec<u8>>::new()));
    let sink = commands.clone();
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 0, in_base: 0, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let (mut sda, mut scl) = (true, true);
        let (mut bits, mut nbits, mut ack) = (0u8, 0usize, false);
        let mut current: Option<Vec<u8>> = None;
        h.external = Some(Box::new(move |chip, _| {
            let driven = |n: u8| chip.uio_oe >> n & 1 == 1 && chip.uio_out >> n & 1 == 0;
            let (d, c) = (!driven(0) && !ack, !driven(1));
            if c && scl && d != sda {
                if !d {
                    current = Some(Vec::new()); // start
                    nbits = 0;
                } else if let Some(cmd) = current.take() {
                    sink.borrow_mut().push(cmd); // stop
                }
            }
            if c && !scl && current.is_some() {
                if nbits < 8 {
                    bits = bits >> 1 | u8::from(d) << 7;
                }
                nbits += 1;
                if nbits == 8 {
                    current.as_mut().unwrap().push(bits);
                }
            }
            if !c && scl && current.is_some() {
                // ACK from the falling edge after bit 8 to the one after it.
                ack = nbits == 8;
                if nbits == 9 {
                    nbits = 0;
                }
            }
            (sda, scl) = (!driven(0) && !ack, c);
            chip.uio_in = (chip.uio_in & !3) | u8::from(sda) | u8::from(scl) << 1;
        }));
        h.enable(1);
        let digits = tm1637::hex(0x1A2F, 4);
        let words = tm1637::display(&digits, 5);
        feed(&mut h, 0, &words, |h| while h.read(reg::FSTAT) >> 8 & 1 == 0 { h.read(reg::rxf(0)); });
        h.ticks(9 * 4 * 12);
        assert_eq!(digits, [0x06, 0x77, 0x5B, 0x71]);
        assert_eq!(*commands.borrow(), [vec![0x40], vec![0xC0, 0x06, 0x77, 0x5B, 0x71], vec![0x8D]]);
    })
}

#[test]
fn qspi_flash_read() -> TestResult {
    use programs::qspi;
    // IO0..IO3 on GPIO 0 to 3, SCK GPIO 8, CS GPIO 9. A flash model:
    // command and address on IO0 as SCK rises, 8 dummy clocks, then
    // nibbles put out as SCK falls.
    let program = qspi::read();
    let memory: Vec<u8> = (0..1024u32).map(|i| (i * 7 + 3) as u8).collect();
    let commands = Rc::new(RefCell::new(Vec::new()));
    let sink = commands.clone();
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        let (mut sck, mut rises, mut cmd, mut out) = (false, 0usize, 0u32, 0xFu8);
        let mem = memory.clone();
        h.external = Some(Box::new(move |chip, _| {
            let (s, cs) = (out_pin(chip, 0), out_pin(chip, 1));
            if cs {
                rises = 0;
                cmd = 0;
                out = 0xF;
            } else if s && !sck {
                if rises < 32 {
                    let io0 = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 1;
                    cmd = cmd << 1 | u32::from(io0);
                    if rises == 31 {
                        sink.borrow_mut().push(cmd);
                    }
                }
                rises += 1;
            } else if !s && sck && rises >= 40 && cmd >> 24 == 0x6B {
                let n = rises - 40;
                let byte = mem[((cmd & 0xFF_FFFF) as usize + n / 2) % mem.len()];
                out = if n % 2 == 0 { byte >> 4 } else { byte & 15 };
            }
            sck = s;
            chip.uio_in = (chip.uio_in & !15) | out;
        }));
        h.enable(1);
        let mut words = Vec::new();
        for (address, count) in [(0x100u32, 3u32), (0x3FE, 1)] {
            h.write(reg::txf(0), qspi::read_command(address));
            h.write(reg::txf(0), count - 1);
            h.ticks(4 * (40 + 8 * count as usize * 3) + 100);
            words.extend(read_words(&mut h, 0, count as usize));
            let expected: Vec<u32> = (0..count as usize)
                .map(|w| (0..4).fold(0u32, |v, b| v << 8 | u32::from(memory[(address as usize + 4 * w + b) % 1024])))
                .collect();
            assert_eq!(words[words.len() - count as usize..], expected, "read at {address:#x}");
        }
        assert_eq!(*commands.borrow(), [0x6B00_0100, 0x6B00_03FE]);
    })
}

#[test]
fn smbus_with_pec() -> TestResult {
    use programs::{i2c, smbus};
    let program = i2c::controller(2);
    let writes = Rc::new(RefCell::new(Vec::new()));
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { set_base: 0, in_base: 0, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        h.external = Some(Box::new(smbus_device(0x5A, [[0x11, 0x22], [0, 0], [0, 0], [0, 0]], writes.clone())));
        let lines = capture(&mut h, vec![line(0), line(1)]);
        h.enable(1);
        let mut got = Vec::new();
        let mut run = |h: &mut Harness<'_>, words: Vec<u32>| {
            let n = words.len();
            feed(h, 0, &words, |h| {
                while h.read(reg::FSTAT) >> 8 & 1 == 0 {
                    got.push(h.read(reg::rxf(0)));
                }
            });
            h.ticks(n * 9 * 16 + 200);
            while h.read(reg::FSTAT) >> 8 & 1 == 0 {
                got.push(h.read(reg::rxf(0)));
            }
            std::mem::take(&mut got)
        };
        let w = run(&mut h, smbus::write(0x5A, 0x02, &[0x34, 0x12]));
        assert!(w.iter().all(|&x| x & 1 == 0), "every byte acknowledged");
        let r = run(&mut h, smbus::read(0x5A, 0x02, 2));
        assert_eq!(smbus::check_read(0x5A, 0x02, &r), Some(vec![0x34, 0x12]), "Read Word, PEC checked");
        let r0 = run(&mut h, smbus::read(0x5A, 0x00, 2));
        assert_eq!(smbus::check_read(0x5A, 0x00, &r0), Some(vec![0x11, 0x22]));
        let mut bad = r0.clone();
        bad[3] ^= 2;
        assert_eq!(smbus::check_read(0x5A, 0x00, &bad), None, "a corrupted byte");
        let none = run(&mut h, smbus::write(0x33, 0x00, &[1]));
        assert_eq!(none[0] & 1, 1, "no device at 0x33");
        assert_eq!(writes.borrow()[0], [0xB4, 0x02, 0x34, 0x12, smbus::pec(&[0xB4, 0x02, 0x34, 0x12])]);
        // The SMBus specification's example: CRC-8 of "123456789" is 0xF4.
        assert_eq!(smbus::pec(b"123456789"), 0xF4);
        // The same transactions read by sigrok's I2C decoder, PEC bytes
        // included (the controller keeps writing after a NACK: stopping is
        // the host's choice).
        let got = sigrok("smbus", &lines.borrow(), 1_000_000, "i2c:sda=0:scl=1", "i2c=start:repeat-start:stop:ack:nack:address-read:address-write:data-read:data-write");
        let pec = |b: &[u8]| format!("{:02X}", smbus::pec(b));
        let expected = [
            "Start", "Write", "Address write: 5A", "ACK", "Data write: 02", "ACK", "Data write: 34", "ACK", "Data write: 12", "ACK",
            &format!("Data write: {}", pec(&[0xB4, 0x02, 0x34, 0x12])), "ACK", "Stop",
            "Start", "Write", "Address write: 5A", "ACK", "Data write: 02", "ACK", "Start repeat", "Read", "Address read: 5A", "ACK",
            "Data read: 34", "ACK", "Data read: 12", "ACK", &format!("Data read: {}", pec(&[0xB4, 0x02, 0xB5, 0x34, 0x12])), "NACK", "Stop",
            "Start", "Write", "Address write: 5A", "ACK", "Data write: 00", "ACK", "Start repeat", "Read", "Address read: 5A", "ACK",
            "Data read: 11", "ACK", "Data read: 22", "ACK", &format!("Data read: {}", pec(&[0xB4, 0x00, 0xB5, 0x11, 0x22])), "NACK", "Stop",
            "Start", "Write", "Address write: 33", "NACK", "Data write: 00", "NACK", "Data write: 01", "NACK",
            &format!("Data write: {}", pec(&[0x66, 0x00, 0x01])), "NACK", "Stop",
        ];
        assert_eq!(got, expected);
    })
}

#[test]
fn microwire_eeprom_read() -> TestResult {
    use programs::{microwire, spi};
    assert_eq!(microwire::read(0x2A, 6) >> 23, 0b1_10_101010);
    assert_eq!(microwire::write_enable(6) >> 23, 0b1_00_110000);
    assert_eq!(microwire::write(5, 0xBEEF, 6) >> 7, 0b1_01_000101 << 16 | 0xBEEF);
    let memory: [u16; 64] = std::array::from_fn(|i| (i as u16).wrapping_mul(0x9E37) ^ 0x5A5A);
    let program = spi::master_mode(0, 3, 3, microwire::read_bits(6));
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.external = Some(Box::new(eeprom_93c46(memory)));
        let lines = capture(&mut h, vec![output(0), output(1), input(0)]);
        h.enable(1);
        for address in [0u16, 0x2A, 63, 7] {
            h.write(reg::txf(0), microwire::read(address, 6));
            h.ticks(26 * 12 + 60);
            assert_eq!(microwire::data(h.read(reg::rxf(0))), memory[usize::from(address)], "address {address}");
        }
        // sigrok's Microwire decoder needs a chip select line, which this
        // test leaves to the host: the frames as 26-bit SPI mode 0 words
        // (start bit, opcode, address, then the dummy 0 and the data).
        let addresses = [0u16, 0x2A, 63, 7];
        let a = sigrok("microwire", &lines.borrow(), 1_000_000, "spi:mosi=0:clk=1:miso=2:wordsize=26", "spi=mosi-data");
        let sent: Vec<String> = addresses.iter().map(|&x| format!("{:X}", microwire::read(x, 6) >> 6)).collect();
        assert_eq!(a, sent);
        let b = sigrok("microwire", &lines.borrow(), 1_000_000, "spi:mosi=0:clk=1:miso=2:wordsize=26", "spi=miso-data");
        let read: Vec<String> = addresses.iter().map(|&x| format!("{:X}", 0x3FE_0000 | u32::from(memory[usize::from(x)]))).collect();
        assert_eq!(b, read);
    })
}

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
    bytes_msb_first(&bytes)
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
                bits.extend(bytes_msb_first(&self.regs.cid));
                bits
            }
            (false, 3) => sd_response(3, u32::from(self.regs.rca) << 16 | 0x0500, true),
            (false, 7) => sd_response(7, 0x0700, true),
            (false, 17) => {
                let mut data = vec![true; 8];
                data.push(false);
                data.extend(bytes_msb_first(&self.regs.block));
                data.extend(msb_first(u32::from(programs::sd::crc16(&self.regs.block)), 16));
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
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 1, set_base: 1, in_base: 0, jmp_pin: 1, side_base: 2 };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        h.external = Some(Box::new(move |chip, _| {
            let host_cmd = (chip.uio_oe & 0b10 != 0).then_some(chip.uio_out & 0b10 != 0);
            let clk = chip.uio_out & 0b100 != 0;
            let (cmd, dat) = model.borrow_mut().clock(clk, host_cmd);
            chip.uio_in = (chip.uio_in & !0b11) | u8::from(cmd) << 1 | u8::from(dat);
        }));
        h.set_quad(true);
        h.enable(1);
        let mut run = |h: &mut Harness<'_>, index: u8, arg: u32, response: Response, data: usize| -> (Vec<u8>, Option<Vec<u8>>) {
            h.write_burst(reg::txf(0), &sd::transaction(index, arg, response, data));
            let words: Vec<u32> = (0..sd::response_words(response)).map(|_| receive(h, 0)).collect();
            let block = (data > 0).then(|| {
                let words: Vec<u32> = (0..sd::block_words(data)).map(|_| receive(h, 0)).collect();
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
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() } });
        h.external = Some(Box::new(move |chip, _| {
            let miso = model.borrow_mut().clock(out_pin(chip, 1), out_pin(chip, 0));
            drive(chip, 0, miso);
        }));
        h.enable(1);
        let mut exchange = |h: &mut Harness<'_>, words: Vec<u32>| -> Vec<u8> {
            let mut got = Vec::new();
            feed(h, 0, &words, |h| drain(h, 0, &mut got));
            while got.len() < words.len() {
                h.ticks(100);
                drain(h, 0, &mut got);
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
    with_chip(|mut h| {
        let pad = Rc::new(RefCell::new(Pad4021 { pressed: 0, bits: 8, index: 0, clock: true, latches: 0 }));
        let model = pad.clone();
        // CLOCK on GPIO 8, LATCH on GPIO 9, DATA on input GPIO 8; steps of
        // 5 clocks instead of 1 us.
        let (nes8, snes) = (nes::read(8, 6), nes::read(16, 6));
        let latch_high = Rc::new(RefCell::new(0usize));
        let latch_count = latch_high.clone();
        h.external = Some(Box::new(move |chip, _| {
            if out_pin(chip, 1) {
                *latch_count.borrow_mut() += 1;
            }
            let data = model.borrow_mut().clock(out_pin(chip, 0), out_pin(chip, 1));
            drive(chip, 0, data);
        }));
        let pads = capture(&mut h, vec![output(0), input(0), output(1)]);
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
            h.write(reg::txf(0), 0);
            let word = receive(&mut h, 0);
            assert_eq!(nes::buttons(word, bits), pressed, "{bits} buttons: {word:08x}");
            // LATCH: 12 steps of 5 clocks.
            assert_eq!(*latch_high.borrow(), 60, "latch pulse");
        }
        assert_eq!(pad.borrow().latches, 2);
        // sigrok's NES gamepad decoder on its SPI decoder (steps of 5 clocks
        // are 1 us).
        let got = sigrok("nes", &pads.borrow(), 5_000_000, "spi:clk=0:miso=1:cpol=1:cpha=0,nes_gamepad", "nes_gamepad");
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
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() } });
        h.external = Some(Box::new(move |chip, _| {
            let data = model.borrow_mut().clock(out_pin(chip, 1), out_pin(chip, 0));
            drive(chip, 0, data);
        }));
        h.enable(0b01);
        h.ticks(50);
        let pads = capture(&mut h, vec![output(1), output(0), input(0)]);
        // Selected now: CLK went high when the program started.
        {
            let mut p = pad.borrow_mut();
            (p.bit, p.rx) = (0, 0);
        }
        let mut answer = Vec::new();
        for word in psx::poll() {
            h.write(reg::txf(0), word);
            answer.push(receive(&mut h, 0));
        }
        let bytes = psx::bytes(&answer);
        assert_eq!(pad.borrow().received, [0x01, 0x42, 0x00, 0x00, 0x00], "the pad got the poll LSB first");
        assert_eq!(bytes[1..3], [0x41, 0x5A]);
        assert_eq!(psx::buttons(&bytes), Some(0x4021), "Select, Start... as sent");
        // sigrok's SPI decoder, mode 3, LSB first.
        // Each byte: the pad's, then the console's.
        let got = sigrok("psx", &pads.borrow(), 60_000_000, "spi:clk=0:mosi=1:miso=2:cpol=1:cpha=1:bitorder=lsb-first", "spi=mosi-data:miso-data");
        assert_eq!(got, ["FF", "01", "41", "42", "5A", "00", "DE", "00", "BF", "00"]);
    })
}

/// Records GPIO 9 next to `record`'s GPIO 8, at the same point of the
/// clock: chains a second monitor behind the first.
fn record_second(h: &mut Harness<'_>) -> Rc<RefCell<Vec<bool>>> {
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    let mut first = h.monitor.take().expect("a recording");
    h.monitor = Some(Box::new(move |chip, cycle| {
        first(chip, cycle);
        sink.borrow_mut().push(out_pin(chip, 1));
    }));
    samples
}

#[test]
fn spacewire_data_strobe_link() -> TestResult {
    use programs::{parallel, spacewire, spacewire::Char};
    // D on GPIO 8, S on GPIO 9: 2 Mbit/s, 30 clocks a bit.
    let program = parallel::out(2, 30);
    let chars = [Char::Null, Char::Null, Char::Fct, Char::Data(0x00), Char::Data(0xA5), Char::Data(0xFF), Char::Eop, Char::Null, Char::Data(0x3C), Char::Eep, Char::Null];
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, ..Pins::default() } });
        let lines = record(&mut h, |chip| chip.uo_out & 1 == 1);
        let strobe = record_second(&mut h);
        h.set_quad(true);
        let words = spacewire::words(&chars);
        h.write_burst(reg::txf(0), &words[..words.len().min(8)]);
        h.enable(0b01);
        for chunk in words[8.min(words.len())..].chunks(4) {
            while h.read(reg::FSTAT) >> 16 & 1 == 1 {
                h.ticks(100);
            }
            h.write_burst(reg::txf(0), &chunk[..1]);
            for &w in &chunk[1..] {
                while h.read(reg::FSTAT) >> 16 & 1 == 1 {
                    h.ticks(100);
                }
                h.write(reg::txf(0), w);
            }
        }
        h.ticks(16 * 30 * 9);
        // The receiver's view: D at every change of D xor S, which comes
        // exactly once a bit.
        let (d, s) = (lines.borrow(), strobe.borrow());
        let n = d.len().min(s.len());
        let mut bits = Vec::new();
        let mut changes = Vec::new();
        for t in 1..n {
            if (d[t] ^ s[t]) != (d[t - 1] ^ s[t - 1]) {
                bits.push(d[t]);
                changes.push(t);
            }
        }
        assert!(changes.windows(2).all(|w| w[1] - w[0] == 30), "D xor S changes every bit");
        assert_eq!(bits, spacewire::bits(&chars));
        assert_eq!(spacewire::decode(&bits), Some(chars.to_vec()));
        // A flipped bit is a parity error.
        let mut bad = bits.clone();
        bad[20] = !bad[20];
        assert_eq!(spacewire::decode(&bad), None);
    })
}
