//! Synchronous buses: SPI, I2C and relatives.

use crate::bench::*;

#[test]
fn spi_all_modes() -> TestResult {
    use programs::spi;
    let words = [0xA5C3u32, 0x0F0F, 0x8001, 0x1234];
    for mode in 0..4u8 {
        let program = spi::master_mode(mode, 3, 2, 16);
        Harness::with_chip(|mut h| {
            h.load(&program);
            let pins = Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() };
            h.configure(0, &program, SmSetup { clkdiv: 1, pins });
            // MISO is MOSI looped back.
            h.loop_back();
            h.enable(1);
            h.ticks(20);
            let lines = h.capture(vec![Probe::output(0), Probe::output(1), Probe::input(0)]);
            for &w in &words {
                h.write(Reg::txf(0), w << 16);
            }
            h.ticks(4 * 16 * 10 + 200);
            let decoder = format!("spi:mosi=0:clk=1:miso=2:cpol={}:cpha={}:wordsize=16", mode >> 1, mode & 1);
            let expected: Vec<String> = words.iter().map(|w| format!("{w:X}")).collect();
            let name = format!("spi_mode{mode}");
            assert_eq!(Sigrok::decode(&name, &lines.borrow(), 1_000_000, &decoder, "spi=mosi-data"), expected, "mode {mode}");
            assert_eq!(Sigrok::decode(&name, &lines.borrow(), 1_000_000, &decoder, "spi=miso-data"), expected, "mode {mode}");
        })?;
    }
    Ok(())
}

#[test]
fn i2c() -> TestResult {
    use programs::i2c;
    const ADDRESS: u8 = 0x42;
    // The target on SM1, with the monitor on SM3 that tells it of STARTs.
    let (controller, target, monitor) = (i2c::controller(4), i2c::target(ADDRESS, 0), i2c::monitor(0, 2));
    Harness::with_chip(|mut h| {
        // Open drain: SDA and SCL are low when any pin drives them
        // (controller on GPIO 0 and 1, target on 2 and 3).
        let sda = |chip: &Chip<'_>| chip.uio_oe & 0b0101 == 0;
        let scl = |chip: &Chip<'_>| chip.uio_oe & 0b1010 == 0;
        h.set_external(move |chip, _| {
            let lines = u8::from(sda(chip)) | u8::from(scl(chip)) << 1;
            chip.uio_in = lines | lines << 2;
        });
        h.load_into(0b01, &controller);
        h.load_into(0b10, &target);
        let bus = |base: u8| Pins { set_base: base, out_base: base, in_base: base, jmp_pin: base, ..Pins::default() };
        // 5 clocks a step, 100 a bit: 100 kHz at 10 Msamples/s.
        h.configure(0, &controller, SmSetup { clkdiv: 4, pins: bus(0) });
        h.configure(1, &target, SmSetup { clkdiv: 0, pins: bus(2) });
        h.load_into(0b1000, &monitor);
        h.configure(3, &monitor, SmSetup { clkdiv: 0, pins: Pins { in_base: 2, jmp_pin: 3, ..Pins::default() } });
        for sm in 0..2 {
            h.exec(sm, instr!(set(pins, 0)));
            h.exec(sm, instr!(set(pindirs, 0)));
        }
        h.enable(0b1011);
        h.ticks(100);
        let lines = h.capture(vec![Probe::new(sda), Probe::new(scl)]);
        for byte in [0x3C, 0xC3] {
            h.write(Reg::txf(1), byte);
        }
        let w = ADDRESS << 1;
        let words = [
            i2c::write(true, w, false),
            i2c::write(false, 0x10, false),
            i2c::write(false, 0xA5, true),
            i2c::write(true, 0x23 << 1, true),
            i2c::write(true, w, false),
            i2c::write(false, 0x05, false),
            i2c::write(true, w | 1, false),
            i2c::read(false, false),
            i2c::read(true, true),
        ];
        // The controller pushes a word per byte: read them, or it stalls.
        let mut replies = Vec::new();
        for &word in &words {
            h.feed(0, &[word], |_| {});
            h.ticks(1500);
            replies.push(h.read(Reg::rxf(0)));
        }
        h.ticks(500);
        // A read word's byte is above its acknowledge bit.
        assert_eq!(replies[7..].iter().map(|r| (r >> 1) as u8).collect::<Vec<_>>(), [0x3C, 0xC3]);
        let got = Sigrok::decode(
            "i2c",
            &lines.borrow(),
            10_000_000,
            "i2c:sda=0:scl=1",
            "i2c=start:repeat-start:stop:ack:nack:address-read:address-write:data-read:data-write",
        );
        let expected = [
            "Start", "Write", "Address write: 42", "ACK", "Data write: 10", "ACK", "Data write: A5", "ACK", "Stop",
            "Start", "Write", "Address write: 23", "NACK", "Stop",
            "Start", "Write", "Address write: 42", "ACK", "Data write: 05", "ACK",
            "Start repeat", "Read", "Address read: 42", "ACK", "Data read: 3C", "ACK", "Data read: C3", "NACK", "Stop",
        ];
        assert_eq!(got, expected);
    })
}

#[test]
fn mdio() -> TestResult {
    use programs::mdio;
    let program = mdio::controller(3);
    let mut registers = [0u16; 32];
    registers[2] = 0x0022;
    registers[3] = 0x1622;
    let mut phy = MdioPhy::new(1, registers);
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() };
        // 12 clocks an MDC period: 2.5 MHz at 30 Msamples/s.
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.set_external(move |chip, _| phy.clock(chip));
        let lines = h.capture(vec![Probe::output(0), Probe::new(|chip: &Chip<'_>| chip.uio_in & 1 == 1)]);
        h.enable(1);
        let frames = [mdio::read(1, 2), mdio::read(1, 3), mdio::write(1, 4, 0x01E1), mdio::read(1, 4)];
        for &w in &frames {
            h.write(Reg::txf(0), w);
        }
        h.ticks(frames.len() * 64 * 12 + 200);
        let got = Sigrok::decode("mdio", &lines.borrow(), 30_000_000, "mdio:mdc=0:mdio=1", "mdio=decode:frame-error");
        assert_eq!(
            got,
            [
                "READ:  0022 PHYAD: 01 REGAD: 02",
                "READ:  1622 PHYAD: 01 REGAD: 03",
                "WRITE: 01E1 PHYAD: 01 REGAD: 04",
                "READ:  01E1 PHYAD: 01 REGAD: 04",
            ]
        );
    })
}

#[test]
fn jtag() -> TestResult {
    use programs::jtag;
    // TDI GPIO 8, TMS 9, TCK 10; TDO (input GPIO 8) is TDI looped back.
    let program = jtag::probe(2, 2);
    let mut pairs = vec![(true, false); 5]; // Test-Logic-Reset
    pairs.extend([(false, false), (true, false), (true, false), (false, false), (false, false)]); // to Shift-IR
    let ir = 0b1110u32;
    pairs.extend((0..4).map(|i| (i == 3, ir >> i & 1 == 1)));
    pairs.extend([(true, false), (false, false), (true, false), (false, false), (false, false)]); // Update-IR, Idle, to Shift-DR
    let dr = 0xDEAD_BEEFu32;
    pairs.extend((0..32).map(|i| (i == 31, dr >> i & 1 == 1)));
    pairs.extend([(true, false), (false, false), (false, false)]); // Update-DR, Idle
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, side_base: 10, in_base: 8, ..Pins::default() } });
        h.loop_back();
        let lines = h.capture(vec![Probe::output(0), Probe::output(1), Probe::output(2), Probe::input(0)]);
        h.enable(1);
        h.feed(0, &jtag::pack(&pairs), |_| {});
        h.ticks(pairs.len() * 8 + 200);
        let got = Sigrok::decode(
            "jtag",
            &lines.borrow(),
            8_000_000,
            "jtag:tdi=0:tms=1:tck=2:tdo=3",
            "jtag=bitstring-tdi:bitstring-tdo:update-ir:update-dr",
        );
        let dr_bits = format!("{dr:032b} (0x{dr:x}), 32 bits");
        assert_eq!(
            got,
            [
                "IR TDI: 1110 (0xe), 4 bits".to_string(),
                "IR TDO: 1110 (0xe), 4 bits".into(),
                "UPDATE-IR".into(),
                format!("DR TDI: {dr_bits}"),
                format!("DR TDO: {dr_bits}"),
                "UPDATE-DR".into(),
            ]
        );
    })
}

#[test]
fn sd_bus_commands() -> TestResult {
    use programs::sd::{self, Response};
    let program = sd::bus();
    Harness::with_chip(|mut h| {
        h.load(&program);
        // DAT0 on GPIO 0, CMD on GPIO 1, CLK on GPIO 2; 2 clocks a step,
        // CLK at 15 MHz (sample rate as in the chip: 60 Msamples/s).
        let pins = Pins { out_base: 1, set_base: 1, in_base: 0, jmp_pin: 1, side_base: 2 };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        // CMD pulled up when nobody drives it.
        h.set_external(|chip, _| {
            let cmd = chip.uio_oe & 0b10 == 0 || chip.uio_out & 0b10 != 0;
            chip.uio_in = (chip.uio_in & !0b11) | u8::from(cmd) << 1 | 1;
        });
        let cmd: Probe = Probe::new(|chip| chip.uio_oe & 0b10 == 0 || chip.uio_out & 0b10 != 0);
        let clk: Probe = Probe::new(|chip| chip.uio_out & 0b100 != 0);
        let lines = h.capture(vec![cmd, clk]);
        h.set_quad(true);
        h.enable(1);
        let commands = [(0u8, 0u32, "GO_IDLE_STATE (0)"), (8, 0x1AA, "SEND_IF_COND (8)"), (55, 0, "APP_CMD (55)"), (41, 0x40FF_8000, "Unknown (41)"), (17, 0x200, "READ_SINGLE_BLOCK (17)")];
        for (index, arg, _) in commands {
            h.write_burst(Reg::txf(0), &sd::transaction(index, arg, Response::None, 0));
            h.ticks(4 * 60 + 200);
        }
        // No card answers: the decoder takes some commands for the
        // responses it expects, but decodes each command's fields.
        let got = Sigrok::decode("sd_bus_commands", &lines.borrow(), 60_000_000, "sdcard_sd:cmd=0:clk=1", "sdcard_sd");
        let fields: Vec<&String> = got.iter().filter(|t| ["Command:", "Argument:", "CRC:"].iter().any(|p| t.starts_with(p))).collect();
        let expected: Vec<String> = commands
            .iter()
            .flat_map(|&(index, arg, name)| {
                let crc = sd::command(index, arg)[5] >> 1;
                [format!("Command: {name}"), format!("Argument: 0x{arg:08x}"), format!("CRC: 0x{crc:x}")]
            })
            .collect();
        assert_eq!(fields, expected.iter().collect::<Vec<_>>());
    })
}

#[test]
fn sd_spi_commands() -> TestResult {
    use programs::{sd, spi};
    let program = spi::master_mode(0, 2, 2, 8);
    Harness::with_chip(|mut h| {
        h.load(&program);
        // MOSI on GPIO 8, SCK on GPIO 9; MISO (input GPIO 8) answers R1
        // 0x01 to every command, after a byte of 0xFF.
        h.configure(0, &program, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, side_base: 9, in_base: 8, ..Pins::default() } });
        let lines = h.capture(vec![Probe::output(0), Probe::output(1), Probe::input(0)]);
        let (mut sck, mut bit, mut byte, mut count) = (false, 0u32, 0u8, 0usize);
        h.set_external(move |chip, _| {
            let now = chip.output(1);
            if now && !sck {
                bit += 1;
                if bit == 8 {
                    bit = 0;
                    count += 1;
                }
            }
            if !now && sck || bit == 0 {
                // The byte after the 6 command bytes and one byte of 0xFF.
                byte = if count % 8 == 7 { 0x01 } else { 0xFF };
            }
            sck = now;
            chip.drive(0, byte >> (7 - bit) & 1 == 1);
        });
        h.enable(1);
        let commands = [(0u8, 0u32), (8, 0x1AA), (55, 0), (41, 0x4000_0000), (17, 0x200)];
        let mut sink = Vec::new();
        for (index, arg) in commands {
            h.feed(0, &sd::spi_command(index, arg, 2), |h| h.drain(0, &mut sink));
        }
        h.feed(0, &[0xFF << 24], |h| h.drain(0, &mut sink));
        h.ticks(2000);
        let got = Sigrok::decode("sd_spi_commands", &lines.borrow(), 15_000_000, "spi:mosi=0:clk=1:miso=2,sdcard_spi", "sdcard_spi");
        let fields: Vec<&String> = got.iter().filter(|t| ["Command:", "Argument:", "CRC7:", "R1:"].iter().any(|p| t.starts_with(p))).collect();
        let names = ["CMD0 (GO_IDLE_STATE)", "CMD8 (SEND_IF_COND)", "CMD55 (APP_CMD)", "ACMD41 (SD_SEND_OP_COND)", "CMD17 (READ_SINGLE_BLOCK)"];
        let expected: Vec<String> = commands
            .iter()
            .zip(names)
            .flat_map(|(&(index, arg), name)| {
                let crc = sd::command(index, arg)[5] >> 1;
                [format!("Command: {name}"), format!("Argument: 0x{arg:04x}"), format!("CRC7: 0x{crc:x}"), "R1: 0x01".into()]
            })
            .collect();
        assert_eq!(fields, expected.iter().collect::<Vec<_>>());
    })
}
