//! USB at low and full speed.

use crate::bench::*;

/// Reads a packet of `len` bytes (from the PID on) from `usb::rx` on state
/// machine `sm`: its data words, then the count word `n`, one to three bits
/// over the packet (the end of packet; three only at full speed).
fn usb_packet(h: &mut Harness<'_>, sm: u8, len: usize) -> Vec<u8> {
    let bits = 8 * len;
    let mut words: Vec<u32> = Vec::new();
    let n = loop {
        // The count word comes after (bits + extra) / 32 + 1 data words.
        let word = h.receive(sm);
        if words.len() >= (bits + 1) / 32 + 1 && words.len() == (word as usize) / 32 + 1 {
            assert!((bits + 1..=bits + 3).contains(&(word as usize)), "{word} bits for {len} bytes");
            break word as usize;
        }
        assert!(words.len() <= (bits + 3) / 32 + 1, "no count word for {len} bytes: {words:x?}");
        words.push(word);
    };
    words.push(n as u32);
    ferisc::programs::usb::packet(&words)
}

#[test]
fn usb_low_speed_loopback() -> TestResult {
    use ferisc::programs::usb;
    use ferisc_harness::UsbPacket;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    // The transmitter on SM0 drives D- GPIO 8 and D+ GPIO 9 (outputs only,
    // so always on); the pads loop back to the inputs GPIO 8 and 9, where
    // the receiver (SM1) and the transmitter's end of packet detector
    // listen. 3 clocks per step, 11 steps per bit.
    let (link, rx) = (usb::half_duplex(11, 3, 5), usb::rx(11, 5));
    h.load_into(0b01, &link);
    h.load_into(0b10, &rx);
    let pins = Pins {
        out_base: 8,
        set_base: 8,
        in_base: 8,
        ..Pins::default()
    };
    h.configure(0, &link, SmSetup { clkdiv: 2, pins });
    h.configure(1, &rx, SmSetup { clkdiv: 2, pins });
    h.exec(0, instr!(set(pins, 1))); // idle J
    h.set_external(|chip, _| {
        chip.ui_in = (chip.ui_in & !0b1_1000) | (chip.uo_out & 0b11) << 3
    });
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    h.set_monitor(move |chip, _| {
        sink.borrow_mut().push(chip.uo_out & 3)
    });
    h.ticks(10);
    h.enable(0b11);
    // Data packets (long runs of ones take stuff bits), a token, a
    // handshake and an empty data packet.
    let payloads: [&[u8]; 3] = [
        &[0x80, 0x06, 0x00, 0x01, 0x00, 0x00, 0x12, 0x00],
        &[0xFF, 0xFF, 0xFF, 0xFD, 0x00, 0x7E],
        &[0x3F],
    ];
    let mut packets: Vec<Vec<u8>> = Vec::new();
    for (pid, payload) in [0xC3u8, 0x4B, 0xC3].into_iter().zip(payloads) {
        let check = (Crc::USB.reflected_check(&BitOrder::LsbFirst.to_bits(payload)) as u16).to_le_bytes();
        assert_eq!(usb::crc16(payload), check, "the host's CRC");
        packets.push([&[pid][..], payload, &check].concat());
    }
    packets.push(vec![0x69, 0x00, 0x10]);
    packets.push(vec![0xD2]);
    packets.push([&[0x4B][..], &usb::crc16(&[])].concat());
    for packet in &packets {
        let from = samples.borrow().len();
        for word in usb::frame(packet) {
            h.queue(0, word);
        }
        // The receiver's words: the packet, then one or two bits of the end
        // of packet.
        let bits = 8 * packet.len();
        let mut words: Vec<u32> = (0..(bits + 2) / 32 + 1)
            .map(|_| h.receive(1))
            .collect();
        let n = h.receive(1) as usize;
        assert!(n == bits + 1 || n == bits + 2, "{packet:02x?}: {n} bits");
        words.push(n as u32);
        assert_eq!(&usb::packet(&words), packet, "received");
        // The pair: SYNC, NRZI with stuff bits, the end of packet.
        h.ticks(33 * 4);
        assert_eq!(
            &UsbPacket::from_samples(&samples.borrow()[from..], 33).bytes,
            packet,
            "on the pair"
        );
        assert_eq!(
            h.read(Reg::IRQ),
            0,
            "the receiver took the end of packet flag"
        );
    }
    Ok(())
}

#[test]
fn usb_low_speed_device_on_two_state_machines() -> TestResult {
    // 1.5 Mbit/s at 60 MHz: 40 clocks per bit, 10 steps of 4 clocks. D- on
    // GPIO 0, D+ on GPIO 1 (the line idles at J with D- high).
    usb_device_control_read(10, 3)
}

#[test]
fn usb_full_speed_device_on_two_state_machines() -> TestResult {
    // 12 Mbit/s at 60 MHz: 5 clocks per bit, 5 steps of 1 clock. The same
    // programs with the pair the other way round: D+ on GPIO 0, D- on
    // GPIO 1 (a full-speed line idles at J with D+ high).
    usb_device_control_read(5, 0)
}

/// A control read between the host model and a device on SM2 (`usb::rx`)
/// and SM3 (`usb::half_duplex`, the 4-word FIFO), `bit_steps` steps of
/// `clkdiv + 1` clocks per bit, the pair on GPIO 0 and 1 (J's high line
/// first).
fn usb_device_control_read(bit_steps: u8, clkdiv: u16) -> TestResult {
    use ferisc::programs::usb;
    use ferisc_harness::UsbHost;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    let (rx, link) = (usb::rx(bit_steps, 2), usb::half_duplex(bit_steps, if bit_steps > 5 { 3 } else { 1 }, 2));
    h.load_into(0b0100, &rx);
    h.load_into(0b1000, &link);
    let pins = Pins {
        in_base: 0,
        out_base: 0,
        set_base: 0,
        ..Pins::default()
    };
    h.configure(2, &rx, SmSetup { clkdiv, pins });
    h.configure(3, &link, SmSetup { clkdiv, pins });
    let clocks = usize::from(bit_steps) * (usize::from(clkdiv) + 1);
    h.set_quad(true);
    let host = Rc::new(RefCell::new(UsbHost::new(clocks, 0)));
    let model = host.clone();
    h.set_external(move |chip, _| model.borrow_mut().clock(chip));
    h.ticks(10);
    h.enable(0b1100);

    // The CRC helper against the reference model.
    let payload = [0x12, 0x01, 0x10, 0x01, 0x00, 0x00, 0x00, 0x08];
    let check = (Crc::USB.reflected_check(&BitOrder::LsbFirst.to_bits(&payload)) as u16).to_le_bytes();
    assert_eq!(usb::crc16(&payload), check);

    let wait_host = |h: &mut Harness<'_>| {
        while !host.borrow().is_idle() {
            h.ticks(400);
        }
    };
    // A control read, as at enumeration: SETUP token, DATA0, the device's
    // ACK; IN token, the device's DATA1, the host's ACK; then an OUT token
    // and an empty DATA1 for the status stage, ACK.
    let setup = [0x80, 0x06, 0x00, 0x01, 0x00, 0x00, 0x40, 0x00];
    let data0: Vec<u8> = [&[0xC3][..], &setup, &usb::crc16(&setup)].concat();
    let data1: Vec<u8> = [&[0x4B][..], &payload, &usb::crc16(&payload)].concat();
    let empty: Vec<u8> = [&[0x4B][..], &usb::crc16(&[])].concat();
    let script: [(&[u8], Option<&[u8]>); 6] = [
        (&[0x2D, 0x00, 0x10], None),         // SETUP to address 0, endpoint 0
        (&data0, Some(&[0xD2])),             // DATA0, the device ACKs
        (&[0x69, 0x00, 0x10], Some(&data1)), // IN, the device answers DATA1
        (&[0xD2], None),                     // the host ACKs
        (&[0xE1, 0x00, 0x10], None),         // OUT
        (&empty, Some(&[0xD2])),             // empty DATA1, ACK
    ];
    let mut device_packets = 0;
    for (index, (packet, answer)) in script.into_iter().enumerate() {
        host.borrow_mut().send(packet);
        wait_host(&mut h);
        assert_eq!(
            usb_packet(&mut h, 2, packet.len()),
            packet,
            "packet {index}: what the device received"
        );
        if let Some(answer) = answer {
            // One quad burst: at full speed a word lasts 160 clocks.
            h.write_burst(Reg::txf(3), &usb::frame(answer));
            // The device sends it, then lets the pair go.
            let mut tries = 0;
            while host.borrow().sent_count() == device_packets || h.chip().uio_oe & 0b11 != 0 {
                h.ticks(400);
                tries += 1;
                assert!(tries < 1000, "packet {index}: no answer");
            }
            let sent = host.borrow().sent_packet(device_packets).bytes;
            assert_eq!(
                sent, answer,
                "packet {index}: the device's answer on the pair"
            );
            device_packets += 1;
            // The receiver saw it too; the host drops it.
            assert_eq!(
                usb_packet(&mut h, 2, answer.len()),
                answer,
                "packet {index}: the device's own packet"
            );
        }
    }
    assert_eq!(host.borrow().collision_count(), 0);
    assert_eq!(
        h.read(Reg::IRQ) & 1 << 2,
        0,
        "the receiver took every end of packet"
    );
    assert_eq!(
        h.read(Reg::FSTAT) >> 8 & 0b1100,
        0b1100,
        "nothing left in the RX FIFOs"
    );
    Ok(())
}
