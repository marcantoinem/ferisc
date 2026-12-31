//! The transmitter's line, the receiver, and one into the other.

use crate::bench::*;

#[test]
fn tx_line_follows_802_3() -> TestResult {
    let mut h = new_chip()?;
    let pair = transmitter(&mut h);
    h.enable(0b0001);
    h.ticks(100);
    for (seed, len) in [(1u8, 60usize), (2, 64)] {
        let frame = frame(seed, len);
        let start = pair.borrow().len();
        send(&mut h, &pair, &frame);
        let bits = [preamble(), line_bits(&frame)].concat();
        h.ticks(bits.len() * 2 * HALF + 1200);
        let samples = pair.borrow();
        let first = start
            + samples[start..]
                .iter()
                .position(|&s| s != 0)
                .expect("a frame");
        for (index, &level) in ManchesterCode.encode(&bits).iter().enumerate() {
            let at = first + index * HALF;
            let want = if level { HIGH } else { LOW };
            assert!(
                samples[at..at + HALF].iter().all(|&s| s == want),
                "frame {seed}: half bit {index} should be {want:02b} for {HALF} clocks, got {:?}",
                &samples[at..at + HALF]
            );
        }
        // End of transmission: positive for 16 clocks (267 ns after the last
        // bit), then idle through the interframe gap.
        let end = first + bits.len() * 2 * HALF;
        assert!(
            samples[end..end + 16].iter().all(|&s| s == HIGH),
            "frame {seed}: end of transmission"
        );
        assert!(
            samples[end + 16..end + 16 + 576].iter().all(|&s| s == 0),
            "frame {seed}: idle after the frame"
        );
    }
    Ok(())
}

#[test]
fn tx_link_pulses() -> TestResult {
    let mut h = new_chip()?;
    let pair = transmitter(&mut h);
    h.enable(0b0001);
    h.ticks(2_000_000);
    let samples = pair.borrow();
    let rises: Vec<usize> = samples
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w[0] == 0 && w[1] != 0)
        .map(|(i, _)| i + 1)
        .collect();
    assert_eq!(rises.len(), 2, "two link pulses in 33 ms");
    for &at in &rises {
        assert!(
            samples[at..at + 6].iter().all(|&s| s == HIGH) && samples[at + 6] == 0,
            "a 100 ns positive pulse"
        );
    }
    // 802.3: 16 ms +- 8 ms apart.
    let period = (rises[1] - rises[0]) as f64 / 60e3;
    assert!(
        (8.0..=24.0).contains(&period),
        "link pulse period {period} ms"
    );
    Ok(())
}

/// Receives `frames` from a generated line, reading the FIFO as it fills.
fn receive_line(frames: &[Vec<u8>], skip: usize, stretch: i64) -> TestResult {
    let (levels, data_starts) = line(frames, skip, stretch);
    let mut h = new_chip()?;
    receiver(&mut h);
    h.set_quad(true);
    let origin = Rc::new(RefCell::new(None::<u64>));
    let at = origin.clone();
    drive_line(&mut h, move |_, cycle| {
        let start = *at.borrow_mut().get_or_insert(cycle);
        levels
            .get((cycle - start) as usize)
            .copied()
            .unwrap_or(false)
    });
    h.enable(0b0010);
    let origin = origin.borrow().unwrap_or(h.cycle());
    for (index, frame) in frames.iter().enumerate() {
        let what = format!(
            "skip {skip}, stretch {stretch}, frame {index} ({} bytes)",
            frame.len()
        );
        let (bytes, count) = receive(&mut h, Some(origin + data_starts[index]));
        assert_eq!(count as usize, 8 * (frame.len() + 4), "{what}: count");
        assert_eq!(bytes, with_fcs(frame), "{what}");
        let residue = Crc::ETHERNET.remainder(&BitOrder::LsbFirst.to_bits(&bytes));
        assert_eq!(residue, 0xC704_DD7B, "{what}: the host's FCS check");
    }
    Ok(())
}

#[test]
fn rx_receives_frames() -> TestResult {
    // A link pulse first, then two frames, the preamble whole or cut short.
    for skip in [0, 23] {
        receive_line(&[frame(3, 60), frame(4, 100)], skip, 0)?;
    }
    Ok(())
}

#[test]
fn rx_follows_the_transmitter_clock() -> TestResult {
    // One half bit in `stretch` a clock longer (a slower transmitter) or
    // shorter (a faster one): 1.7 % off, and 200 ppm over a longest frame,
    // the worst 802.3 allows between two stations.
    for stretch in [20, -20] {
        receive_line(&[frame(5, 60), frame(6, 100)], 5, stretch)?;
    }
    for stretch in [1600, -1600] {
        receive_line(&[frame(7, 1514)], 5, stretch)?;
    }
    Ok(())
}

#[test]
fn tx_to_rx() -> TestResult {
    let mut h = new_chip()?;
    let pair = transmitter(&mut h);
    receiver(&mut h);
    // The comparator reads 1 while TD+ is above TD-.
    drive_line(&mut h, |chip, _| chip.uo_out & 3 == HIGH);
    h.enable(0b0011);
    h.ticks(100);
    for seed in 5..8u8 {
        // Short frames, so that each fits the FIFOs at once.
        let frame = frame(seed, 20);
        send(&mut h, &pair, &frame);
        let (bytes, count) = receive(&mut h, None);
        assert_eq!(count as usize, 8 * (frame.len() + 4), "frame {seed}: count");
        assert_eq!(bytes, with_fcs(&frame), "frame {seed}");
    }
    assert_eq!(h.read(Reg::IRQ), 0, "no flag left");
    Ok(())
}
