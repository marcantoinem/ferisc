//! DMX512 and RDM.

use crate::bench::*;

/// Decodes DMX512 packets from the line, one sample per clock, `bit`
/// clocks per bit: the break and mark-after-break lengths, then the slots.
fn dmx_decode(samples: &[bool], bit: usize) -> Vec<(usize, usize, Vec<u8>)> {
    let mut packets = Vec::new();
    let mut i = 0;
    while let Some(start) = samples[i..].iter().position(|&s| !s) {
        let brk = start + i;
        let brk_len = samples[brk..]
            .iter()
            .position(|&s| s)
            .unwrap_or(samples.len() - brk);
        if brk + brk_len >= samples.len() {
            break;
        }
        let mab = brk + brk_len;
        let mab_len = samples[mab..]
            .iter()
            .position(|&s| !s)
            .unwrap_or(samples.len() - mab);
        let mut slots = Vec::new();
        let mut j = mab + mab_len;
        loop {
            // A start bit: 11 bits, 2 stop bits high.
            let sample = |k: usize| samples[j + k * bit + bit / 2];
            assert!(!sample(0), "start bit");
            slots.push((1..=8).fold(0u8, |b, k| b | u8::from(sample(k)) << (k - 1)));
            assert!(sample(9) && sample(10), "two stop bits");
            j += 11 * bit;
            // The next slot starts within two bits, unless the packet is
            // over: then the line idles, or the next break comes (longer
            // than any slot's low levels).
            match samples[j..].iter().position(|&s| !s) {
                Some(gap) if gap < 2 * bit => {
                    let low = samples[j + gap..]
                        .iter()
                        .position(|&s| s)
                        .unwrap_or(samples.len());
                    if low > 10 * bit {
                        break;
                    }
                    j += gap;
                }
                _ => break,
            }
        }
        packets.push((brk_len, mab_len, slots));
        i = j;
    }
    packets
}

#[test]
fn dmx512_packets() -> TestResult {
    use ferisc::programs::dmx512;
    const US: usize = 60;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    let program = dmx512::tx();
    h.load(&program);
    h.configure(
        0,
        &program,
        SmSetup {
            clkdiv: 59,
            pins: Pins {
                out_base: 8,
                set_base: 8,
                ..Pins::default()
            },
        },
    );
    h.exec(0, instr!(set(pins, 1)));
    h.ticks(2 * US); // the instruction runs on the next step, 1 us apart
    let line = h.record(|chip| chip.uo_out & 1 == 1);
    h.enable(1);
    let packets: [&[u8]; 2] = [
        &[0x00, 0xFF, 0x80, 0x00, 0x01, 0x7F, 0x55, 0xAA, 0x10],
        &[0xCC, 0x01, 0x02],
    ];
    for slots in packets {
        h.queue(0, slots.len() as u32 - 1);
        for &slot in slots {
            h.queue(0, u32::from(slot));
        }
    }
    h.ticks(1000 * US);
    let decoded = dmx_decode(&line.borrow(), 4 * US);
    assert_eq!(decoded.len(), 2);
    for ((brk, mab, slots), expected) in decoded.into_iter().zip(packets) {
        assert!(brk >= 92 * US, "break of {} us", brk / US);
        assert!(
            (12 * US..=20 * US).contains(&mab),
            "mark after break of {} us",
            mab / US
        );
        assert_eq!(slots, expected);
    }
    Ok(())
}

#[test]
fn dmx512_receiver() -> TestResult {
    use programs::dmx512;
    // Steps of 2 clocks instead of 1 us; two packets of 4 slots.
    let (tx, rx) = (dmx512::tx(), dmx512::rx());
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        h.loop_back();
        let wire = h.capture(vec![Probe::output(0)]);
        h.enable(0b11);
        let packets = [[0u32, 255, 128, 1], [0x17, 0, 0x55, 0xAA]];
        let mut got = Vec::new();
        for p in &packets {
            let words: Vec<u32> = std::iter::once(3).chain(p.iter().copied()).collect();
            h.feed(0, &words, |h| h.drain(1, &mut got));
            for _ in 0..6 {
                h.ticks(150);
                h.drain(1, &mut got);
            }
        }
        let expected: Vec<u32> = packets
            .iter()
            .flat_map(|p| std::iter::once(dmx512::BREAK).chain(p.iter().map(|&s| s << 24)))
            .collect();
        assert_eq!(got, expected);
        // The receiver and sigrok's DMX512 decoder read the same line alike.
        let decoders = "uart:rx=0:baudrate=250000:stop_bits=2,dmx512:format=hex:show_zero=yes";
        let s = Sigrok::decode("dmx512_rx", &wire.borrow(), 2_000_000, decoders, "dmx512=startcode:chan_data:break:error");
        // (It shows the slots of start code 0 only.)
        let mut seen = vec!["BREAK".to_string(), "STARTCODE 00".to_string()];
        seen.extend(packets[0][1..].iter().enumerate().map(|(i, s)| format!("CHANNEL {}: {s:02X}", i + 1)));
        seen.extend(["BREAK".to_string(), "STARTCODE 17".to_string()]);
        assert_eq!(s, seen);
    })
}

#[test]
fn dmx_rdm_get_device_info() -> TestResult {
    use programs::{dmx512, rdm};
    // A controller's GET DEVICE_INFO and the fixture's response, each sent
    // by dmx512::tx (with its break) and read by dmx512::rx. Steps of 2
    // clocks instead of 1 us.
    let request = rdm::Packet {
        destination: [0x12, 0x34, 0, 0, 0, 1],
        source: [0x7F, 0xF0, 0, 0, 0, 2],
        transaction: 7,
        port: 1,
        message_count: 0,
        sub_device: 0,
        command_class: rdm::GET_COMMAND,
        pid: rdm::DEVICE_INFO,
        data: vec![],
    };
    let response = rdm::Packet {
        destination: request.source,
        source: request.destination,
        port: 0,
        command_class: rdm::GET_COMMAND_RESPONSE,
        data: vec![0x01, 0x00, 0x01, 0x02, 0x01, 0x01, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ..request.clone()
    };
    let (tx, rx) = (dmx512::tx(), dmx512::rx());
    Harness::with_chip(|mut h| {
        h.load_into(0b01, &tx);
        h.load_into(0b10, &rx);
        let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
        h.configure(0, &tx, SmSetup { clkdiv: 1, pins });
        h.configure(1, &rx, SmSetup { clkdiv: 1, pins });
        h.exec(0, instr!(set(pins, 1)));
        h.loop_back();
        let wire = h.capture(vec![Probe::output(0)]);
        h.enable(0b11);
        for packet in [&request, &response] {
            let bytes = rdm::encode(packet);
            let mut got = Vec::new();
            let words: Vec<u32> = std::iter::once(bytes.len() as u32 - 1).chain(bytes.iter().map(|&b| u32::from(b))).collect();
            h.feed(0, &words, |h| h.drain(1, &mut got));
            for _ in 0..10 {
                h.ticks(200);
                h.drain(1, &mut got);
            }
            assert_eq!(got[0], dmx512::BREAK);
            let received: Vec<u8> = got[1..].iter().map(|&w| (w >> 24) as u8).collect();
            assert_eq!(rdm::decode(&received).as_ref(), Some(packet));
        }
        // sigrok: a break, start code 0xCC, then the bytes of each packet.
        let decoders = "uart:rx=0:baudrate=250000:stop_bits=2,dmx512:format=hex:show_zero=yes";
        let got = Sigrok::decode("dmx_rdm", &wire.borrow(), 2_000_000, decoders, "dmx512=startcode:break");
        assert_eq!(got, ["BREAK", "STARTCODE CC", "BREAK", "STARTCODE CC"]);
        let got = Sigrok::decode("dmx_rdm_bytes", &wire.borrow(), 2_000_000, "uart:rx=0:baudrate=250000:stop_bits=2", "uart=rx-data");
        // (A break reads as a 00 byte.)
        let expected: Vec<String> = [&request, &response].iter().flat_map(|p| [vec![0], rdm::encode(p)].concat()).map(|b| format!("{b:02X}")).collect();
        assert_eq!(got, expected);
        let mut bad = rdm::encode(&request);
        bad[10] ^= 1;
        assert_eq!(rdm::decode(&bad), None, "checksum");
    })
}
