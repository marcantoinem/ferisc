//! Ethernet and USB on one chip.

use crate::bench::*;

/// Reads a USB packet of `len` bytes from `usb::rx` on state machine `sm`.
fn usb_packet(h: &mut Harness<'_>, sm: u8, len: usize) -> Vec<u8> {
    let bits = 8 * len;
    let mut words: Vec<u32> = (0..(bits + 2) / 32 + 1).map(|_| h.receive(sm)).collect();
    let n = h.receive(sm) as usize;
    assert!(n == bits + 1 || n == bits + 2, "{n} bits for {len} bytes");
    words.push(n as u32);
    ferisc::programs::usb::packet(&words)
}

/// Ethernet and USB at once, all four state machines busy: the 10BASE-T
/// transmitter (SM0) wired to the receiver (SM1), and a USB low-speed
/// device on SM2 and SM3, its line coders separate from Ethernet's, that
/// answers a host while frames go through.
#[test]
fn ethernet_and_usb_together() -> TestResult {
    use ferisc::programs::usb;
    use ferisc_harness::UsbHost;
    let mut h = new_chip()?;
    let pair = transmitter(&mut h);
    receiver(&mut h);
    // USB at 1.5 Mbit/s: 40 clocks per bit, 10 steps of 4 clocks. D- on
    // GPIO 0, D+ on GPIO 1.
    let (rx, link) = (usb::rx(10, 2), usb::half_duplex(10, 3, 2));
    h.load_into(0b0100, &rx);
    h.load_into(0b1000, &link);
    let pins = Pins {
        in_base: 0,
        out_base: 0,
        set_base: 0,
        ..Pins::default()
    };
    h.configure(2, &rx, SmSetup { clkdiv: 3, pins });
    h.configure(3, &link, SmSetup { clkdiv: 3, pins });
    let host = Rc::new(RefCell::new(UsbHost::new(40, 0)));
    let model = host.clone();
    // Clocks with both pairs busy.
    let both = Rc::new(RefCell::new(0usize));
    let count = both.clone();
    h.set_external(move |chip, _| {
        // The comparator reads 1 while TD+ is above TD-.
        let bit = chip.uo_out & 3 == HIGH;
        chip.ui_in = (chip.ui_in & 0x7F) | u8::from(bit) << 7;
        let mut usb = model.borrow_mut();
        let usb_busy = !usb.is_idle() || chip.uio_oe & 3 != 0;
        usb.clock(chip);
        if chip.uo_out & 3 != 0 && usb_busy {
            *count.borrow_mut() += 1;
        }
    });
    h.enable(0b1111);
    h.ticks(100);

    for (device_packets, seed) in (0..3u8).enumerate() {
        // The host sends a data packet (4.3k clocks), and a frame goes out
        // at the same time (1.5k clocks; short, so that it fits the RX FIFO
        // until the host reads it).
        let payload: Vec<u8> = (0..8)
            .map(|i| seed.wrapping_mul(31).wrapping_add(i))
            .collect();
        let pid = if seed % 2 == 0 { 0xC3 } else { 0x4B };
        let data: Vec<u8> = [&[pid][..], &payload, &usb::crc16(&payload)].concat();
        host.borrow_mut().send(&data);
        let frame = frame(10 + seed, 20);
        send(&mut h, &pair, &frame);
        assert_eq!(
            usb_packet(&mut h, 2, data.len()),
            data,
            "round {seed}: the host's data packet"
        );
        // The device's ACK goes out while the host reads the frame.
        for word in usb::frame(&[0xD2]) {
            h.write(Reg::txf(3), word);
        }
        let (bytes, count) = receive(&mut h, None);
        assert_eq!(
            count as usize,
            8 * (frame.len() + 4),
            "round {seed}: frame count"
        );
        assert_eq!(bytes, with_fcs(&frame), "round {seed}: frame");
        let mut tries = 0;
        while host.borrow().sent_count() == device_packets || h.chip().uio_oe & 0b11 != 0 {
            h.ticks(400);
            tries += 1;
            assert!(tries < 100, "round {seed}: no ACK");
        }
        let sent = host.borrow().sent_packet(device_packets).bytes;
        assert_eq!(sent, [0xD2], "round {seed}: the device's ACK");
        assert_eq!(
            usb_packet(&mut h, 2, 1),
            [0xD2],
            "round {seed}: the device's own ACK"
        );
    }
    let both = *both.borrow();
    assert!(both > 3 * 1000, "both pairs busy for {both} clocks only");
    assert_eq!(host.borrow().collision_count(), 0);
    assert_eq!(h.read(Reg::IRQ), 0, "no flag left");
    Ok(())
}
