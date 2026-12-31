//! Links that use the line coder.

use crate::bench::*;

#[test]
fn usb_power_delivery() -> TestResult {
    use programs::{bmc, spdif, usb_pd};
    use usb_pd::Sop;
    let caps = [usb_pd::fixed_pdo(5000, 3000), usb_pd::fixed_pdo(9000, 3000)];
    let mut words = usb_pd::encode(Sop::Sop, usb_pd::header(usb_pd::SOURCE_CAPABILITIES, 2, 0, true, true), &caps);
    words.extend(usb_pd::encode(Sop::Sop, usb_pd::header(usb_pd::GOOD_CRC, 0, 0, false, false), &[]));
    words.extend(usb_pd::encode(Sop::Sop, usb_pd::header(usb_pd::REQUEST, 1, 1, false, false), &[usb_pd::request(2, 2000, 3000)]));
    words.extend(bmc::encode(&usb_pd::hard_reset_bits()));
    let program = spdif::tx();
    Harness::with_chip(|mut h| {
        h.load(&program);
        // 8 clocks a half cell: 300 kbit/s is 4.8 Msamples/s.
        h.configure(0, &program, SmSetup { clkdiv: 7, pins: Pins { out_base: 8, ..Pins::default() } });
        let line = h.capture(vec![Probe::output(0)]);
        h.feed(0, &words[..8], |_| {});
        h.enable(1);
        h.feed(0, &words[8..], |_| {});
        // The decoder ends a packet after 1 ms of idle.
        h.ticks(8 * 256 + 6000);
        let got = Sigrok::decode("usb_pd", &line.borrow(), 4_800_000, "usb_power_delivery:cc1=0:fulltext=yes", "usb_power_delivery=text:warning");
        // Without the packet numbers and times.
        let got: Vec<&str> = got.iter().map(|t| t.split_once("): ").map_or(t.as_str(), |x| x.1)).collect();
        assert_eq!(
            got,
            [
                "(r3) SRC[0]: SOURCE CAP - [1] [Fixed] 5V 3A (15W) - [2] [Fixed] 9V 3A (27W)",
                "(r3) SNK[0]: GOOD CRC",
                "(r3) SNK[1]: REQUEST - [1] (PDO #2: Fixed 9V) 2A (operating) / 3A (max)",
                "HRST",
            ]
        );
    })
}

#[test]
fn can() -> TestResult {
    use programs::can;
    let (tx, rx) = (can::tx(), can::rx(1));
    let frames = [(0x123u16, vec![0xDEu8, 0xAD, 0xBE, 0xEF, 0x00, 0x00, 0xFF, 0xFF]), (0x7EF, vec![]), (0x000, vec![0x00, 0x1F])];
    Harness::with_chip(|mut h| {
        // The bus is the wired AND of the transmitter (GPIO 8) and the
        // receiver's acknowledge (GPIO 9), read on input GPIO 8.
        let bus = |chip: &Chip<'_>| chip.uo_out & 0b11 == 0b11;
        h.set_external(move |chip, _| {
            let level = bus(chip);
            chip.drive(0, level);
        });
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        // 5 clocks a step, 10 steps a bit: 1 Mbit/s at 50 Msamples/s.
        h.configure(0, &tx, SmSetup { clkdiv: 4, pins: Pins { out_base: 8, set_base: 8, in_base: 8, ..Pins::default() } });
        h.configure(1, &rx, SmSetup { clkdiv: 4, pins: Pins { out_base: 9, set_base: 9, in_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        h.exec(1, instr!(set(pins, 1)));
        h.ticks(20);
        h.enable(0b11);
        let line = h.capture(vec![Probe::new(bus)]);
        for (id, data) in &frames {
            let bits = CanFrame { id: *id, data: data.clone() }.to_bits();
            h.write(Reg::txf(0), bits.len() as u32 - 1);
            for chunk in bits.chunks(32) {
                h.write(Reg::txf(0), chunk.iter().enumerate().fold(0, |w, (i, &b)| w | u32::from(b) << (31 - i)));
            }
            h.ticks(50 * (bits.len() * 5 / 4 + 45));
            h.drain(1, &mut Vec::new());
            h.drain(0, &mut Vec::new());
        }
        let got = Sigrok::decode("can", &line.borrow(), 50_000_000, "can:can_rx=0", "can=id:dlc:data:ack-slot:warning");
        let expected: Vec<String> = frames
            .iter()
            .flat_map(|(id, data)| {
                let mut v = vec![format!("Identifier: {id} (0x{id:x})"), format!("Data length code: {}", data.len())];
                v.extend(data.iter().enumerate().map(|(i, b)| format!("Data byte {i}: 0x{b:02x}")));
                v.push("ACK slot: ACK".into());
                v
            })
            .collect();
        // No warning: stuffing, CRC-15 and the fixed-form bits are right.
        assert_eq!(got, expected);
    })
}

/// Whether sigrok's CAN decoder finds the end of a CAN FD frame: it also
/// destuffs the stuff count and CRC field as if their stuff bits were
/// dynamic, so it miscounts when five equal bits come before a fixed stuff
/// bit there. (It also gives 16-byte frames a CRC-21; the test has none.)
fn sigrok_reads_can_fd(bits: &[bool], len: usize) -> bool {
    let width = if len > 16 { 21 } else { 17 };
    let tail = 4 + width + (4 + width as usize).div_ceil(4);
    (bits.len() - tail..bits.len()).all(|p| !(bits[p - 5..p].iter().all(|&b| b == bits[p - 5]) && bits[p] != bits[p - 5]))
}

#[test]
fn can_fd() -> TestResult {
    use programs::can_fd;
    // Frames of 7, 12, 20 and 64 bytes whose CRC field the decoder reads
    // (the first that does for each length).
    let frames: Vec<(u16, Vec<u8>)> = [(0x123u16, 7usize), (0x7EF, 12), (0x055, 20), (0x400, 64)]
        .into_iter()
        .map(|(id, len)| {
            (0u8..=255)
                .map(|k| (id, (0..len).map(|i| (i as u8).wrapping_mul(37).wrapping_add(k)).collect::<Vec<u8>>()))
                .find(|(id, data)| sigrok_reads_can_fd(&can_fd::frame(*id, data, false), len))
                .expect("a frame the decoder reads")
        })
        .collect();
    let (tx, rx) = (can_fd::tx(20), can_fd::rx(20, 0));
    let (c17, c21) = (can_fd::checker(20, false, 0), can_fd::checker(20, true, 0));
    Harness::with_chip(|mut h| {
        // Transmitter GPIO 8, the checkers' acknowledge GPIO 9 and 10; the
        // bus is their wired AND, read on input GPIO 8.
        let bus = |chip: &Chip<'_>| chip.uo_out & 0b111 == 0b111;
        h.set_external(move |chip, _| {
            let level = bus(chip);
            chip.drive(0, level);
        });
        for (sm, program) in [&tx, &rx, &c17, &c21].into_iter().enumerate() {
            h.load_into(1 << sm, program);
            let out = [8, 11, 9, 10][sm];
            let pins = Pins { out_base: out, set_base: out, in_base: 8, jmp_pin: 8, ..Pins::default() };
            // 3 clocks a step, 20 steps a bit: 1 Mbit/s at 60 Msamples/s.
            h.configure(sm as u8, program, SmSetup { clkdiv: 2, pins });
        }
        for sm in [0, 2, 3] {
            h.exec(sm, instr!(set(pins, 1)));
        }
        h.exec(1, can_fd::rx_start(&rx));
        h.ticks(20);
        h.enable(0b1111);
        let line = h.capture(vec![Probe::new(bus)]);
        h.ticks(12 * 60);
        // The receiver returns up to 18 words a frame: drain the FIFOs as
        // it goes.
        let mut acks = Vec::new();
        let mut drain = |h: &mut Harness<'_>| {
            let empty = h.read(Reg::FSTAT) >> 8;
            for sm in 0..4 {
                if empty >> sm & 1 == 0 {
                    let word = h.read(Reg::rxf(sm));
                    if sm == 0 {
                        acks.push(word);
                    }
                }
            }
        };
        for (id, data) in &frames {
            h.feed(0, &can_fd::words(&can_fd::frame(*id, data, false)), &mut drain);
            // The FIFO still holds up to 8 words.
            for _ in 0..50 {
                h.ticks(500);
                drain(&mut h);
            }
        }
        assert_eq!(acks, [0; 4], "every frame acknowledged");
        let got = Sigrok::decode(
            "can_fd",
            &line.borrow(),
            60_000_000,
            "can:can_rx=0:nominal_bitrate=1000000:fast_bitrate=1000000",
            "can=id:dlc:data:ack-slot:warning",
        );
        let expected: Vec<String> = frames
            .iter()
            .flat_map(|(id, data)| {
                let mut v = vec![format!("Identifier: {id} (0x{id:x})"), format!("Data length code: {}", can_fd::dlc(data.len()))];
                v.extend(data.iter().enumerate().map(|(i, b)| format!("Data byte {i}: 0x{b:02x}")));
                v.push("ACK slot: ACK".into());
                v
            })
            .collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn usb_full_speed() -> TestResult {
    use programs::usb;
    // The same programs as at low speed, with D+ first (GPIO 8, the line
    // that is high at J) and D- on GPIO 9. 1 clock a step, 5 steps a bit:
    // 12 Mbit/s at 60 Msamples/s.
    let (link, rx) = (usb::half_duplex(5, 1, 5), usb::rx(5, 5));
    let payload = [0x12u8, 0x01, 0x00, 0x02, 0x00, 0x00, 0x00, 0x40];
    let packets: Vec<Vec<u8>> = vec![
        vec![0x69, 0x01, 0xE8], // IN to address 1, endpoint 0
        [&[0x4B][..], &payload, &usb::crc16(&payload)].concat(),
        vec![0xD2], // ACK
    ];
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &link);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, ..Pins::default() };
        h.configure(0, &link, SmSetup { clkdiv: 0, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 0, pins });
        h.exec(0, instr!(set(pins, 1))); // idle J
        h.set_external(|chip, _| chip.ui_in = (chip.ui_in & !0b1_1000) | (chip.uo_out & 0b11) << 3);
        let lines = h.capture(vec![Probe::output(0), Probe::output(1)]);
        h.ticks(10);
        h.enable(0b11);
        // A word lasts 160 clocks on the line: the host sends each packet
        // in one quad burst (at most 8 words, the FIFO).
        h.set_quad(true);
        let mut sink = Vec::new();
        for p in &packets {
            h.write_burst(Reg::txf(0), &usb::frame(p));
            for _ in 0..4 {
                h.ticks(200);
                h.drain(1, &mut sink);
                h.drain(0, &mut sink);
            }
        }
        let got = Sigrok::decode(
            "usb_full_speed",
            &lines.borrow(),
            60_000_000,
            "usb_signalling:dp=0:dm=1:signalling=full-speed,usb_packet:signalling=full-speed",
            "usb_packet",
        );
        let crc = |p: &[u8]| u16::from_le_bytes([p[p.len() - 2], p[p.len() - 1]]);
        let mut expected: Vec<String> =
            ["SYNC: 00000001", "PID: IN", "Address: 1", "Endpoint: 0"].map(String::from).to_vec();
        expected.extend(["CRC5: 0x1D", "IN ADDR 1 EP 0", "SYNC: 00000001", "PID: DATA1"].map(String::from));
        expected.extend(payload.iter().map(|b| format!("Databyte: {b:02X}")));
        expected.push(format!("CRC16: 0x{:04X}", crc(&packets[1])));
        expected.extend(["DATA1 [ 12 01 00 02 00 00 00 40 ]", "SYNC: 00000001", "PID: ACK", "ACK"].map(String::from));
        assert_eq!(got, expected);
    })
}

#[test]
fn usb_low_speed() -> TestResult {
    use programs::usb;
    // The link on SM0 drives D- GPIO 8 and D+ GPIO 9, looped back to the
    // inputs for its end of packet detector and the receiver on SM1.
    // 3 clocks a step, 11 steps a bit: 1.5 Mbit/s at 49.5 Msamples/s.
    let (link, rx) = (usb::half_duplex(11, 3, 5), usb::rx(11, 5));
    let setup = [0x80u8, 0x06, 0x00, 0x01, 0x00, 0x00, 0x12, 0x00];
    let packets: Vec<Vec<u8>> = vec![
        vec![0x2D, 0x00, 0x10], // SETUP to address 0, endpoint 0
        [&[0xC3][..], &setup, &usb::crc16(&setup)].concat(),
        vec![0xD2], // ACK
        [&[0x4B][..], &[0xFF, 0xFF, 0xFF, 0xFD][..], &usb::crc16(&[0xFF, 0xFF, 0xFF, 0xFD])].concat(),
    ];
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &link);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, ..Pins::default() };
        h.configure(0, &link, SmSetup { clkdiv: 2, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 2, pins });
        h.exec(0, instr!(set(pins, 1))); // idle J
        h.set_external(|chip, _| chip.ui_in = (chip.ui_in & !0b1_1000) | (chip.uo_out & 0b11) << 3);
        let lines = h.capture(vec![Probe::output(0), Probe::output(1)]);
        h.ticks(10);
        h.enable(0b11);
        let mut sink = Vec::new();
        for p in &packets {
            h.feed(0, &usb::frame(p), |h| {
                h.drain(1, &mut sink);
                h.drain(0, &mut sink);
            });
            for _ in 0..8 {
                h.ticks(200);
                h.drain(1, &mut sink);
                h.drain(0, &mut sink);
            }
        }
        let got = Sigrok::decode(
            "usb",
            &lines.borrow(),
            49_500_000,
            "usb_signalling:dp=1:dm=0:signalling=low-speed,usb_packet:signalling=low-speed",
            "usb_packet",
        );
        // The decoder checks CRC5 and CRC16 and NRZI with stuff bits.
        let crc = |p: &[u8]| u16::from_le_bytes([p[p.len() - 2], p[p.len() - 1]]);
        let mut expected: Vec<String> = ["SYNC: 00000001", "PID: SETUP", "Address: 0", "Endpoint: 0", "CRC5: 0x02", "SETUP ADDR 0 EP 0", "SYNC: 00000001", "PID: DATA0"]
            .map(String::from)
            .to_vec();
        expected.extend(setup.iter().map(|b| format!("Databyte: {b:02X}")));
        expected.push(format!("CRC16: 0x{:04X}", crc(&packets[1])));
        expected.extend(["DATA0 [ 80 06 00 01 00 00 12 00 ]", "SYNC: 00000001", "PID: ACK", "ACK", "SYNC: 00000001", "PID: DATA1"].map(String::from));
        expected.extend(["FF", "FF", "FF", "FD"].map(|b| format!("Databyte: {b}")));
        expected.push(format!("CRC16: 0x{:04X}", crc(&packets[3])));
        expected.push("DATA1 [ FF FF FF FD ]".into());
        assert_eq!(got, expected);
    })
}

#[test]
fn flexray() -> TestResult {
    use programs::flexray;
    let tx = flexray::tx(6, 8);
    let payload = [0xCA, 0xFE, 0x00, 0x42];
    Harness::with_chip(|mut h| {
        h.load(&tx);
        // One clock a step, 6 steps a bit: 10 Mbit/s at 60 Msamples/s.
        h.configure(0, &tx, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 3)));
        // RxD of the transceiver: TxD while TxEN is low, else idle high.
        let bus: Probe = Probe::new(|chip| chip.uo_out & 0b10 != 0 || chip.uo_out & 1 == 1);
        let line = h.capture(vec![bus]);
        h.ticks(300);
        h.set_quad(true);
        h.enable(1);
        h.write_burst(Reg::txf(0), &flexray::frame(flexray::CHANNEL_A, flexray::header(17, true, true, 2, 9), &payload));
        h.ticks(6 * 130 + 300);
        let got = Sigrok::decode("flexray", &line.borrow(), 60_000_000, "flexray:channel=0:channel_type=A:bitrate=10000000", "flexray=fields:warnings");
        let crc = flexray::frame_crc(flexray::CHANNEL_A, &[&flexray::header(17, true, true, 2, 9)[..], &payload].concat());
        let mut expected: Vec<String> = [
            "Transmission start sequence",
            "FSS",
            "Reserved bit: 0",
            "Payload preamble indicator: 0",
            "Null frame indicator: data frame",
            "Sync frame indicator: 1",
            "Startup frame indicator: 1",
            "Frame ID: 17",
            "Payload length: 2",
            "Header CRC: 0x569 (OK)",
            "Cycle: 9",
        ]
        .map(String::from)
        .to_vec();
        expected.extend(payload.iter().enumerate().map(|(i, b)| format!("Data byte {i}: 0x{b:02x}")));
        // Both CRCs checked by the decoder.
        expected.extend([format!("Frame CRC: 0x{crc:X} (OK)"), "Frame end sequence".into(), "Channel idle delimiter".into()]);
        assert_eq!(got, expected);
    })
}
