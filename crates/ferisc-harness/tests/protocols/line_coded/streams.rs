//! HDLC, Manchester and biphase mark links.

use crate::bench::*;

fn pack_lsb(bits: &[bool]) -> Vec<u32> {
    bits.chunks(32)
        .map(|chunk| {
            chunk
                .iter()
                .enumerate()
                .fold(0u32, |word, (i, &bit)| word | u32::from(bit) << i)
        })
        .collect()
}

/// Checks that `samples` holds each of `symbols` for exactly `period` clocks.
fn assert_symbols(samples: &[u8], symbols: &[u8], period: usize, what: &str) {
    for (index, &symbol) in symbols.iter().enumerate() {
        let window = &samples[index * period..(index + 1) * period];
        assert!(
            window.iter().all(|&s| s == symbol),
            "{what}: symbol {index} of {} should be {symbol:02b}, got {window:?}",
            symbols.len()
        );
    }
}

/// Bits of `words`, first at the top.
fn word_bits(words: &[u32]) -> Vec<bool> {
    words.iter().flat_map(|&w| (0..32).rev().map(move |i| w >> i & 1 == 1)).collect()
}

/// Bits of a biphase mark coded line sampled every clock, `half` clocks a
/// half bit: a 1 when a bit has a transition in its middle.
fn bmc_bits(samples: &[bool], half: usize) -> Vec<bool> {
    let r = runs(samples);
    let mut bits = Vec::new();
    let mut i = 1; // the leading idle low run
    while i < r.len() {
        // A long run is a 0 or the trailing half cell, then idle: a
        // spurious 0 after a packet does not matter.
        let one = r[i].1 < half * 3 / 2;
        bits.push(one);
        i += if one { 2 } else { 1 };
    }
    bits
}

#[test]
fn hdlc_frames() -> TestResult {
    let program = programs::hdlc::tx();
    let samples = Rc::new(RefCell::new(Vec::new()));
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    // 25 clocks per step, 4 steps per bit: 500 kbit/s, slow enough for the
    // host to queue the payload while the opening flag goes out.
    let period = 100;
    h.load(&program);
    h.configure(
        2,
        &program,
        SmSetup {
            clkdiv: 24,
            pins: Pins {
                out_base: 8,
                set_base: 8,
                ..Pins::default()
            },
        },
    );
    h.exec(2, instr!(set(pins, 1)));
    h.ticks(60);
    let sink = samples.clone();
    h.set_monitor(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 1)
    });
    h.enable(0b100);

    let payloads: [&[u8]; 3] = [b"123456789", &[0xFF, 0xFF, 0x7E, 0x00, 0xF8], &[0x3F]];
    let mut from = 0;
    for payload in payloads {
        let data = BitOrder::LsbFirst.to_bits(payload);
        h.write(Reg::txf(2), data.len() as u32 - 1);
        for word in pack_lsb(&data) {
            h.write(Reg::txf(2), word);
        }
        h.ticks(period * (data.len() * 6 / 5 + 50));
        let check = !Crc::HDLC.remainder(&data);
        let stream = [data, BitOrder::MsbFirst.to_word_bits(check, 16)].concat();
        let flag = [false, true, true, true, true, true, true, false];
        let line = [
            &flag[..],
            &LineCode::HDLC.encode(&stream, false),
            &flag[..],
            &[true; 4][..],
        ]
        .concat();
        let symbols: Vec<u8> = line.iter().map(|&level| u8::from(level)).collect();
        let samples = samples.borrow();
        let start = from
            + samples[from..]
                .iter()
                .position(|&s| s == 0)
                .expect("a flag");
        assert_symbols(
            &samples[start..],
            &symbols,
            period,
            &format!("payload {payload:02x?}"),
        );
        from = start + symbols.len() * period;
    }
    Ok(())
}

#[test]
fn manchester_stream() -> TestResult {
    use programs::manchester;
    // TX on SM0 and RX on SM1, half bits of 8 steps, the TX 3 % slow.
    let (tx, rx) = (manchester::tx(8), manchester::rx(8));
    let data = [0x5555_5555u32, 0xD391_A5C3, 0x0000_0000, 0xFFFF_FFFF, 0x1234_5678];
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, ..Pins::default() } });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins: Pins { in_base: 8, jmp_pin: 8, ..Pins::default() } });
        // The transmitter 3 % slow: 2.0625 clocks a step.
        h.set_clkdiv(0, 1, 16);
        h.set_external(|chip, _| {
            let level = chip.output(0);
            chip.drive(0, level);
        });
        for &w in &data[..4] {
            h.write(Reg::txf(0), w);
        }
        h.enable(0b11);
        h.write(Reg::txf(0), data[4]);
        let mut got = Vec::new();
        for _ in 0..8 {
            h.ticks(600);
            h.drain(1, &mut got);
        }
        // The payload after the 0101... preamble, as sent.
        let rx_bits = word_bits(&got);
        let payload = word_bits(&data[1..]);
        let found = rx_bits.windows(payload.len()).any(|w| w == &payload[..]);
        assert!(found, "payload not found in {got:08x?}");
    })
}

#[test]
fn usb_pd_messages() -> TestResult {
    use programs::{bmc, spdif, usb_pd};
    use usb_pd::{Packet, Sop};
    assert_eq!(usb_pd::crc32(b"123456789"), 0xCBF4_3926, "CRC-32 check value");
    let caps = [usb_pd::fixed_pdo(5000, 3000), usb_pd::fixed_pdo(9000, 3000)];
    assert_eq!(caps[0], 0x0001_912C);
    let source_caps = usb_pd::header(usb_pd::SOURCE_CAPABILITIES, 2, 0, true, true);
    let good_crc = usb_pd::header(usb_pd::GOOD_CRC, 0, 0, false, false);
    let request = usb_pd::header(usb_pd::REQUEST, 1, 1, false, false);
    let mut words = usb_pd::encode(Sop::Sop, source_caps, &caps);
    words.extend(usb_pd::encode(Sop::Sop, good_crc, &[]));
    words.extend(usb_pd::encode(Sop::SopPrime, request, &[usb_pd::request(2, 2000, 3000)]));
    words.extend(bmc::encode(&usb_pd::hard_reset_bits()));
    // Preambles to push the last bits out of the receiver.
    words.extend(bmc::encode(&[false; 64]));
    let (tx, rx) = (spdif::tx(), bmc::rx(8));
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        // Half bits of 8 clocks: 3.75 Mbit/s instead of 300 kbit/s.
        let pins = Pins { out_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 7, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 0, pins });
        h.loop_back();
        let line = h.record(|chip| chip.output(0));
        let cc = h.capture(vec![Probe::input(0)]);
        h.feed(0, &words[..8], |_| {});
        h.enable(0b11);
        let mut got = Vec::new();
        h.feed(0, &words[8..], |h| h.drain(1, &mut got));
        for _ in 0..10 {
            h.ticks(200);
            h.drain(1, &mut got);
        }
        // sigrok closes a packet after 1 ms of idle (4,800 samples).
        h.ticks(5000);
        // The CC line the receiver saw, at 4.8 Msamples/s: 300 kbit/s for
        // sigrok. The trailing preambles have no start of packet.
        let got_sigrok = Sigrok::decode("bmc_rx", &cc.borrow(), 4_800_000, "usb_power_delivery:cc1=0:fulltext=yes", "usb_power_delivery=text:warning");
        let packets: Vec<&str> = got_sigrok.iter().take(4).map(|l| l.split_once("): ").map_or(l.as_str(), |x| x.1)).collect();
        assert_eq!(
            packets,
            [
                "(r3) SRC[0]: SOURCE CAP - [1] [Fixed] 5V 3A (15W) - [2] [Fixed] 9V 3A (27W)",
                "(r3) SNK[0]: GOOD CRC",
                "(r3) SNK[1]: REQUEST - [1] (PDO #2: Fixed 9V) 2A (operating) / 3A (max)",
                "HRST",
            ],
            "sigrok: {got_sigrok:?}"
        );
        let expected = [
            Packet::Message { sop: Sop::Sop, header: source_caps, objects: caps.to_vec() },
            Packet::Message { sop: Sop::Sop, header: good_crc, objects: vec![] },
            Packet::Message { sop: Sop::SopPrime, header: request, objects: vec![usb_pd::request(2, 2000, 3000)] },
            Packet::HardReset,
        ];
        assert_eq!(usb_pd::decode(&bmc::bits(&got)), expected, "bmc::rx");
        assert_eq!(usb_pd::decode(&bmc_bits(&line.borrow(), 8)), expected, "the line");
        // A flipped bit fails the CRC.
        let mut bits = usb_pd::packet_bits(Sop::Sop, source_caps, &caps);
        bits[64 + 20 + 30] ^= true;
        assert_eq!(usb_pd::decode(&bits), [Packet::Bad(Sop::Sop)]);
    })
}

#[test]
fn em4100_rfid_tags() -> TestResult {
    use programs::{em4100, manchester};
    // A tag emulated by manchester::tx (SM0, 2 % slow) and the reader's
    // manchester::rx (SM1): half bits of 8 steps.
    let (tx, rx) = (manchester::tx(8), manchester::rx(8));
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins: Pins { out_base: 8, ..Pins::default() } });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins: Pins { in_base: 8, jmp_pin: 8, ..Pins::default() } });
        h.set_clkdiv(0, 1, 10);
        h.set_external(|chip, _| {
            let level = chip.output(0);
            chip.drive(0, level);
        });
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(0b11);
        let mut got = Vec::new();
        let words = [em4100::words(0x01, 0x0012_3456, 3), em4100::words(0xA5, 0xDEAD_BEEF, 3)].concat();
        h.feed(0, &words, |h| {
            h.drain(1, &mut got);
        });
        for _ in 0..40 {
            h.ticks(500);
            h.drain(1, &mut got);
        }
        let tags = em4100::decode(&got);
        // The receiver locks during the first frame; the last one may still
        // be in its ISR.
        assert!(tags.len() >= 4, "{tags:x?}");
        assert!(tags.iter().all(|&t| t == (0x01, 0x0012_3456) || t == (0xA5, 0xDEAD_BEEF)), "{tags:x?}");
        assert!(tags.contains(&(0x01, 0x0012_3456)) && tags.contains(&(0xA5, 0xDEAD_BEEF)));
        // sigrok's EM4100 decoder: 64 coil periods of 125 kHz a bit (32
        // clocks here).
        let got = Sigrok::decode("em4100", &line.borrow(), 62_500, "em4100:data=0:polarity=active-low", "em4100=tag:rowparity-err:colparity-err");
        let (a, b) = ("Tag: 0100123456", "Tag: A5DEADBEEF");
        assert_eq!(got[..5], [a, a, a, b, b], "{got:?}");
        // manchester::rx against sigrok on the same line: one list of tags
        // is a run of the other (the reader locks during the first frame,
        // sigrok does not annotate the last one).
        let read: Vec<String> = tags.iter().map(|(v, s)| format!("Tag: {v:02X}{s:08X}")).collect();
        let (short, long) = if read.len() <= got.len() { (&read, &got) } else { (&got, &read) };
        assert!(short.len() >= 4 && long.windows(short.len()).any(|w| w == short.as_slice()), "reader {read:?}, sigrok {got:?}");
        // A known frame: version 0x01, serial 0x00123456.
        let f = em4100::frame(0x01, 0x0012_3456);
        assert_eq!(f[9..14], [false, false, false, false, false], "row 0: 0, even parity");
        assert_eq!(f[14..19], [false, false, false, true, true], "row 1: 1, parity 1");
    })
}

#[test]
fn qi_power_receiver_packets() -> TestResult {
    use programs::{bmc, qi, spdif};
    // Signal strength, a control error of -3, received power: sent by
    // spdif::tx in bi-phase (bmc::encode), read by bmc::rx; half bits of 8
    // clocks instead of 250 us.
    let packets: [(u8, Vec<u8>); 3] = [(qi::SIGNAL_STRENGTH, vec![0x80]), (qi::CONTROL_ERROR, vec![(-3i8) as u8]), (qi::RECEIVED_POWER, vec![0x40])];
    // The line rests low for 32 bit times between packets.
    let mut words = bmc::encode(&[false; 4]);
    for (header, message) in &packets {
        words.extend(bmc::encode(&qi::bits(*header, message, 11)));
        words.extend([0, 0]);
    }
    words.extend(bmc::encode(&[false; 64]));
    let (tx, rx) = (spdif::tx(), bmc::rx(8));
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 7, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 0, pins });
        h.loop_back();
        let line = h.capture(vec![Probe::output(0)]);
        h.set_quad(true);
        h.enable(0b11);
        let mut got = Vec::new();
        h.feed(0, &words, |h| h.drain(1, &mut got));
        for _ in 0..20 {
            h.ticks(500);
            h.drain(1, &mut got);
        }
        assert_eq!(qi::decode(&bmc::bits(&got)), packets.to_vec());
        // sigrok's Qi decoder: 2 kbit/s, a half bit of 8 clocks.
        let got = Sigrok::decode("qi", &line.borrow(), 32_000, "qi:qi=0", "qi=packet-data:packet-checksum-ok:packet-checksum-err");
        assert_eq!(got, ["Signal Strength: 128", "Checksum OK", "Control Error: -3", "Checksum OK", "Received Power: 64", "Checksum OK"]);
    })
}
