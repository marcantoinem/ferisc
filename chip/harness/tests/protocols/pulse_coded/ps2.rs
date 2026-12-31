//! PS/2, both directions.

use crate::bench::*;

/// Levels of (DATA, CLK) for frames a PS/2 device sends, one pair per
/// clock: data set while CLK is high, CLK low for `half` clocks.
fn ps2_wave(frames: &[[bool; 11]], half: usize) -> Vec<(bool, bool)> {
    let mut wave = vec![(true, true); 4 * half];
    for frame in frames {
        for &bit in frame {
            wave.extend(std::iter::repeat_n((bit, true), half / 2));
            wave.extend(std::iter::repeat_n((bit, false), half));
            wave.extend(std::iter::repeat_n((bit, true), half / 2));
        }
        wave.extend(std::iter::repeat_n((true, true), 4 * half));
    }
    wave
}

fn ps2_frame(byte: u8, good_parity: bool) -> [bool; 11] {
    let mut frame = [false; 11];
    for i in 0..8 {
        frame[1 + i] = byte >> i & 1 == 1;
    }
    frame[9] = byte.count_ones().is_multiple_of(2) == good_parity;
    frame[10] = true;
    frame
}

#[test]
fn ps2_keyboard_frames() -> TestResult {
    use ferisc::programs::ps2;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    let program = ps2::rx();
    h.load(&program);
    // A step of 4 us at 60 MHz.
    h.configure(
        2,
        &program,
        SmSetup {
            clkdiv: 239,
            pins: Pins {
                in_base: 8,
                ..Pins::default()
            },
        },
    );
    // 'A' pressed and released, then a frame with a parity error. A CLK
    // half period of 2400 clocks: 12.5 kHz at 60 MHz.
    let codes = [0x1C, 0xF0, 0x1C];
    let mut frames: Vec<[bool; 11]> = codes.iter().map(|&c| ps2_frame(c, true)).collect();
    frames.push(ps2_frame(0x5A, false));
    let mut wave = ps2_wave(&frames, 2400);
    // A frame the device gives up after five bits, CLK back high; one the
    // host stops by holding CLK low in its seventh bit; then a whole one.
    let whole = ps2_wave(&[ps2_frame(0x2D, true)], 2400);
    let bit = |n: usize| 4 * 2400 + n * 2 * 2400;
    wave.extend(&whole[..bit(5)]);
    wave.extend(vec![(true, true); 4 * 2400]);
    wave.extend(&whole[..bit(6) + 2400]);
    wave.extend(vec![(true, false); 8 * 2400]);
    wave.extend(&whole);
    let length = wave.len() as u64;
    let start = h.cycle();
    h.set_external(move |chip, cycle| {
        let (data, clk) = wave[((cycle - start).min(length - 1)) as usize];
        chip.ui_in = (chip.ui_in & !0b1_1000) | u8::from(data) << 3 | u8::from(clk) << 4;
    });
    let lines = h.capture(vec![Probe::input(1), Probe::input(0)]);
    h.enable(0b100);
    h.ticks(length as usize + 100);
    let words: Vec<u32> = (0..4).map(|_| h.read(Reg::rxf(2))).collect();
    // sigrok reads the same frames from the same lines, and the same
    // parity error. It has no notion of a frame cut short, so it takes the
    // two cut short (and the gap after them) for one frame with a bad
    // parity, which the receiver drops.
    let got = Sigrok::decode("ps2_rx", &lines.borrow(), 60_000_000, "ps2:clk=0:data=1", "ps2=word:parity-err");
    let expected = [
        "Data: 1c", "Data: f0", "Data: 1c", "Data: 5a", "Parity error",
        "Data: ad", "Parity error", "Data: 2d",
    ];
    assert_eq!(got, expected);
    let decoded: Vec<_> = words.iter().map(|&w| ps2::decode(w)).collect();
    assert_eq!(
        decoded,
        [Ok(0x1C), Ok(0xF0), Ok(0x1C), Err(ps2::FrameError::Parity)]
    );
    assert_eq!(
        ps2::decode(h.read(Reg::rxf(2))),
        Ok(0x2D),
        "the frame after the two cut short"
    );
    assert_eq!(h.read(Reg::FSTAT) >> 10 & 1, 1, "five frames, five words");
    Ok(())
}

#[test]
fn ps2_host_to_device() -> TestResult {
    use programs::ps2;
    // DATA GPIO 0, CLK GPIO 1, open drain. A keyboard model: sees CLK held
    // low, then DATA low after CLK is released, and clocks 10 bits in (data
    // read while CLK is high) and gives its ACK. Steps of 4 clocks; the
    // keyboard's clock period is 160 clocks.
    let program = ps2::host_tx();
    let received = Rc::new(RefCell::new(Vec::new()));
    let sink = received.clone();
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { set_base: 0, out_base: 0, in_base: 0, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 3, pins });
        h.exec(0, instr!(set(pins, 0)));
        h.exec(0, instr!(set(pindirs, 0)));
        let mut clk_low_since: Option<u64> = None;
        let mut requested = false;
        let mut started: Option<u64> = None;
        let mut bits = Vec::new();
        h.set_external(move |chip, cycle| {
            let driven = |n: u8| chip.uio_oe >> n & 1 == 1 && chip.uio_out >> n & 1 == 0;
            let (host_data, host_clk) = (driven(0), driven(1));
            if host_clk {
                clk_low_since.get_or_insert(cycle);
            } else if let Some(t) = clk_low_since.take() {
                requested = cycle - t >= 100;
            }
            if requested && !host_clk && host_data && started.is_none() {
                started = Some(cycle);
                bits.clear();
            }
            // 11 clock pulses: low 80 clocks, then high 80; the bits are read
            // in the middle of the high half, the ACK driven in pulse 11.
            let (mut dev_clk_low, mut dev_data_low) = (false, false);
            if let Some(s) = started {
                let t = cycle - s;
                let n = (t / 160) as usize;
                let phase = t % 160;
                if n < 11 {
                    dev_clk_low = phase < 80;
                    if phase == 120 && n < 10 {
                        bits.push(!host_data);
                    }
                    dev_data_low = n == 10;
                } else {
                    started = None;
                    requested = false;
                    sink.borrow_mut().push(bits.clone());
                }
            }
            let data = !(host_data || dev_data_low);
            let clk = !(host_clk || dev_clk_low);
            chip.uio_in = (chip.uio_in & !3) | u8::from(data) | u8::from(clk) << 1;
        });
        h.enable(1);
        for b in [0xEDu8, 0x02] {
            h.write(Reg::txf(0), ps2::command(b));
            h.ticks(160 * 4 + 12 * 160 + 400);
        }
        let frames = received.borrow().clone();
        assert_eq!(frames.len(), 2);
        for (bits, b) in frames.iter().zip([0xEDu8, 0x02]) {
            let byte = bits[..8].iter().rev().fold(0u8, |v, &x| v << 1 | u8::from(x));
            assert_eq!(byte, b);
            let ones = bits[..9].iter().filter(|&&x| x).count();
            assert_eq!(ones % 2, 1, "odd parity");
            assert!(bits[9], "stop bit");
        }
        assert_eq!(h.read_words(0, 2), [0, 0], "acknowledged");
    })
}
