//! SPI, quad SPI and Microwire.

use crate::bench::*;

/// An SPI mode 0 master on the target's pins: MOSI, SCK and CS on GPIO
/// inputs 8 to 10 (`ui[5:3]`), MISO read from GPIO 0, pulled up when no
/// one drives it. Each transfer is a CS level for the whole transfer
/// (`selected`: CS low) and bytes; SCK has `half` clocks per phase.
fn spi_target_run(half: usize) -> TestResult {
    use ferisc::programs::spi;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    let (target, select) = (spi::target(8), spi::select());
    h.load_into(0b01, &target);
    h.load_into(0b10, &select);
    h.configure(0, &target, SmSetup { clkdiv: 0, pins: Pins { in_base: 8, out_base: 0, jmp_pin: 10, ..Pins::default() } });
    h.configure(1, &select, SmSetup { clkdiv: 0, pins: Pins { in_base: 10, set_base: 0, ..Pins::default() } });
    // The frames to send, queued before the transfers.
    for byte in [0xA5u32, 0x3C, 0x99] {
        h.write(Reg::txf(0), byte << 24);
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
    h.set_external(move |chip, cycle| {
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
    });
    // MISO as the master reads it: pulled up when the target lets go.
    let miso_line: Probe = Probe::new(|chip| chip.uio_oe & 1 == 0 || chip.uio_out & 1 == 1);
    let pins = h.capture(vec![Probe::input(0), Probe::input(1), Probe::input(2), miso_line]);
    h.enable(0b11);
    origin.set(Some(h.cycle()));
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
    let received: Vec<u32> = (0..5).map(|_| h.read(Reg::rxf(0))).collect();
    assert_eq!(received, [0x12, 0x34, 0x56, 0x78, 0x9A], "MOSI, half period {half}");
    assert_eq!(h.read(Reg::FSTAT) >> 8 & 1, 1, "nothing more: the other target's bytes were ignored");
    // sigrok reads the same transfers: MISO only while CS is low.
    let got = Sigrok::decode(&format!("spi_target_{half}"), &pins.borrow(), 60_000_000, "spi:mosi=0:clk=1:cs=2:miso=3", "spi=mosi-data:miso-data");
    let pairs = ["A5", "12", "3C", "34", "99", "56", "FF", "78", "FF", "9A"];
    assert_eq!(got, pairs, "sigrok (MISO, MOSI), half period {half}");
    Ok(())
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
        let now = chip.output(1);
        if !selected {
            selected = now == cpol;
            sck = now;
        }
        if selected && now != sck {
            let leading = sck == cpol;
            // CPHA 0: read on the leading edge, shift on the trailing one.
            if leading != cpha {
                word = word << 1 | u16::from(chip.output(0));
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
        chip.drive(0, bit);
    }
}

/// A 93C46 in 16-bit organisation (read only): DI sampled on rising SK, DO
/// changes on rising SK; the start bit begins a command.
fn eeprom_93c46(memory: [u16; 64]) -> impl FnMut(&mut Chip<'_>, u64) {
    let (mut sk, mut bits, mut command, mut dout) = (false, 0usize, 0u32, true);
    move |chip, _| {
        let now = chip.output(1);
        if now && !sk {
            let di = chip.output(0);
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
        chip.drive(0, dout);
    }
}

#[test]
fn spi_target() -> TestResult {
    // SCK at clk / 16 and clk / 12.
    spi_target_run(8)?;
    spi_target_run(6)
}

#[test]
fn spi_master_all_modes() -> TestResult {
    use programs::spi;
    let sent = [0xA5C3u16, 0x0F0F, 0x8001];
    let replies = vec![0x1234u16, 0xBEEF, 0x7FFE];
    for mode in 0..4u8 {
        let program = spi::master_mode(mode, 3, 2, 16);
        let got = Rc::new(RefCell::new(Vec::new()));
        Harness::with_chip(|mut h| {
            h.load(&program);
            let pins = Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() };
            h.configure(0, &program, SmSetup { clkdiv: 1, pins });
            h.set_external(spi_device(mode, replies.clone(), got.clone()));
            let sck = h.record(|chip| chip.output(1));
            h.enable(1);
            for &w in &sent {
                h.write(Reg::txf(0), u32::from(w) << 16);
            }
            h.ticks(3 * 16 * 10 + 200);
            assert_eq!(*got.borrow(), sent, "mode {mode}: MOSI");
            let words: Vec<u16> = h.read_words(0, 3).iter().map(|&w| w as u16).collect();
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
fn qspi_flash_read() -> TestResult {
    use programs::qspi;
    // IO0..IO3 on GPIO 0 to 3, SCK GPIO 8, CS GPIO 9. A flash model:
    // command and address on IO0 as SCK rises, 8 dummy clocks, then
    // nibbles put out as SCK falls.
    let program = qspi::read();
    let memory: Vec<u8> = (0..1024u32).map(|i| (i * 7 + 3) as u8).collect();
    let commands = Rc::new(RefCell::new(Vec::new()));
    let sink = commands.clone();
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        let (mut sck, mut rises, mut cmd, mut out) = (false, 0usize, 0u32, 0xFu8);
        let mem = memory.clone();
        h.set_external(move |chip, _| {
            let (s, cs) = (chip.output(0), chip.output(1));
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
        });
        h.enable(1);
        let mut words = Vec::new();
        for (address, count) in [(0x100u32, 3u32), (0x3FE, 1)] {
            h.write(Reg::txf(0), qspi::read_command(address));
            h.write(Reg::txf(0), count - 1);
            h.ticks(4 * (40 + 8 * count as usize * 3) + 100);
            words.extend(h.read_words(0, count as usize));
            let expected: Vec<u32> = (0..count as usize)
                .map(|w| (0..4).fold(0u32, |v, b| v << 8 | u32::from(memory[(address as usize + 4 * w + b) % 1024])))
                .collect();
            assert_eq!(words[words.len() - count as usize..], expected, "read at {address:#x}");
        }
        assert_eq!(*commands.borrow(), [0x6B00_0100, 0x6B00_03FE]);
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
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.set_external(eeprom_93c46(memory));
        let lines = h.capture(vec![Probe::output(0), Probe::output(1), Probe::input(0)]);
        h.enable(1);
        for address in [0u16, 0x2A, 63, 7] {
            h.write(Reg::txf(0), microwire::read(address, 6));
            h.ticks(26 * 12 + 60);
            assert_eq!(microwire::data(h.read(Reg::rxf(0))), memory[usize::from(address)], "address {address}");
        }
        // sigrok's Microwire decoder needs a chip select line, which this
        // test leaves to the host: the frames as 26-bit SPI mode 0 words
        // (start bit, opcode, address, then the dummy 0 and the data).
        let addresses = [0u16, 0x2A, 63, 7];
        let a = Sigrok::decode("microwire", &lines.borrow(), 1_000_000, "spi:mosi=0:clk=1:miso=2:wordsize=26", "spi=mosi-data");
        let sent: Vec<String> = addresses.iter().map(|&x| format!("{:X}", microwire::read(x, 6) >> 6)).collect();
        assert_eq!(a, sent);
        let b = Sigrok::decode("microwire", &lines.borrow(), 1_000_000, "spi:mosi=0:clk=1:miso=2:wordsize=26", "spi=miso-data");
        let read: Vec<String> = addresses.iter().map(|&x| format!("{:X}", 0x3FE_0000 | u32::from(memory[usize::from(x)]))).collect();
        assert_eq!(b, read);
    })
}
