//! I2C and relatives.

use crate::bench::*;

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
    let mut h = Harness::from_runtime(&runtime)?;
    let trace = Rc::new(RefCell::new(Vec::<(bool, bool)>::new()));
    let sink = trace.clone();
    // The stretching device counts SCL falling edges since the last START.
    let (mut edges, mut held_until, mut last) = (0u32, 0u64, (true, true));
    h.set_external(move |chip, cycle| {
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
    });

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
            h.write(Reg::txf(0), w);
        }
        h.ticks(words.len() * 1500 + 1000);
        (0..words.len()).map(|_| h.read(Reg::rxf(0))).collect()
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
        [h.read(Reg::rxf(1)), h.read(Reg::rxf(1))],
        [0x10, 0xA5],
        "the target got the bytes"
    );
    assert_eq!(h.read(Reg::FSTAT) >> 8 & 0b10, 0b10, "and nothing more");
    assert_eq!(h.read(Reg::IRQ), 1 << 2, "STOP flag");
    h.write(Reg::IRQ, 1 << 2);

    // Another address: nobody acknowledges.
    let replies = run(&mut h, &[i2c::write(true, 0x23 << 1, true)]);
    assert_eq!(replies, [(0x23 << 2) | 1]);
    assert_eq!(decoded(&trace), [Start, Byte(0x23 << 1, false), Stop]);
    assert_eq!(
        h.read(Reg::FSTAT) >> 8 & 0b10,
        0b10,
        "the target took nothing"
    );

    // A register read: write the register number, repeated START, read
    // three bytes.
    for byte in [0x3C, 0xC3, 0x00] {
        h.write(Reg::txf(1), byte);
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
    assert_eq!(h.read(Reg::rxf(1)), 0x05);
    assert_eq!(
        h.read(Reg::FSTAT) >> 8 & 0b10,
        0b10,
        "the target took nothing more"
    );
    assert_eq!(
        h.read(Reg::FSTAT) >> 24 & 0b10,
        0b10,
        "and sent every queued byte"
    );

    // Back to back: the target still follows.
    let replies = run(
        &mut h,
        &[i2c::write(true, w, false), i2c::write(false, 0x77, true)],
    );
    assert_eq!(replies, [u32::from(w) << 1, 0x77 << 1]);
    assert_eq!(h.read(Reg::rxf(1)), 0x77);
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
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 0, in_base: 0, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let (mut sda, mut scl) = (true, true);
        let (mut bits, mut nbits, mut ack) = (0u8, 0usize, false);
        let mut current: Option<Vec<u8>> = None;
        h.set_external(move |chip, _| {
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
        });
        h.enable(1);
        let digits = tm1637::hex(0x1A2F, 4);
        let words = tm1637::display(&digits, 5);
        h.feed(0, &words, |h| h.drain(0, &mut Vec::new()));
        h.ticks(9 * 4 * 12);
        assert_eq!(digits, [0x06, 0x77, 0x5B, 0x71]);
        assert_eq!(*commands.borrow(), [vec![0x40], vec![0xC0, 0x06, 0x77, 0x5B, 0x71], vec![0x8D]]);
    })
}

#[test]
fn smbus_with_pec() -> TestResult {
    use programs::{i2c, smbus};
    let program = i2c::controller(2);
    let writes = Rc::new(RefCell::new(Vec::new()));
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { set_base: 0, in_base: 0, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        h.set_external(smbus_device(0x5A, [[0x11, 0x22], [0, 0], [0, 0], [0, 0]], writes.clone()));
        let lines = h.capture(vec![Probe::line(0), Probe::line(1)]);
        h.enable(1);
        let mut got = Vec::new();
        let mut run = |h: &mut Harness<'_>, words: Vec<u32>| {
            let n = words.len();
            h.feed(0, &words, |h| {
                h.drain(0, &mut got);
            });
            h.ticks(n * 9 * 16 + 200);
            h.drain(0, &mut got);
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
        let got = Sigrok::decode("smbus", &lines.borrow(), 1_000_000, "i2c:sda=0:scl=1", "i2c=start:repeat-start:stop:ack:nack:address-read:address-write:data-read:data-write");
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
