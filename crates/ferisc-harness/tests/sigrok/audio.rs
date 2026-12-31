//! Digital audio.

use crate::bench::*;

#[test]
fn i2s() -> TestResult {
    use programs::i2s;
    let frames: [(u16, u16); 4] = [(0x8001, 0x7FFE), (0x1234, 0xFEDC), (0, 0xFFFF), (0x5555, 0xAAAA)];
    let program = i2s::tx(16);
    Harness::with_chip(|mut h| {
        h.load(&program);
        // BCLK on GPIO 8, LRCLK 9, data 10; BCLK = clk / 4: 48 kHz is a
        // sample rate of 6.144 MHz.
        let pins = Pins { side_base: 8, out_base: 10, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        let lines = h.capture(vec![Probe::output(0), Probe::output(1), Probe::output(2)]);
        for &(l, r) in &frames {
            h.write(Reg::txf(0), u32::from(l) << 16 | u32::from(r));
        }
        h.enable(1);
        h.ticks(6 * 128 + 100);
        let got = Sigrok::decode("i2s", &lines.borrow(), 6_144_000, "i2s:sck=0:ws=1:sd=2", "i2s=left:right");
        let expected: Vec<String> = frames
            .iter()
            .flat_map(|&(l, r)| [format!("Left channel: {l:08x}"), format!("Right channel: {r:08x}")])
            .collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn spdif() -> TestResult {
    use programs::spdif;
    let program = spdif::tx();
    let frames: Vec<(i32, i32)> = (0..8).map(|i| (i * 0x1111 - 0x4000, -i * 0x0101)).collect();
    let words = spdif::encode(&frames, &spdif::consumer_status(48_000));
    Harness::with_chip(|mut h| {
        h.load(&program);
        // 4 clocks a half cell: 48 kHz (6.144 M half cells/s) is a sample
        // rate of 24.576 MHz.
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, ..Pins::default() } });
        let line = h.capture(vec![Probe::output(0)]);
        h.feed(0, &words[..8], |_| {});
        h.enable(1);
        h.feed(0, &words[8..], |_| {});
        h.ticks(8 * 128 + 200);
        let got = Sigrok::decode("spdif", &line.borrow(), 24_576_000, "spdif:data=0", "spdif=samples");
        // The decoder locks on at the first right channel preamble.
        let expected: Vec<String> = frames
            .iter()
            .flat_map(|&(l, r)| [l, r])
            .skip(1)
            .map(|s| format!("Audio 0x{:x}", s & 0xFF_FFFF))
            .collect();
        // and gives the last sample at the next preamble.
        assert!(got.len() >= 14);
        assert_eq!(got, expected[..got.len()]);
    })
}

#[test]
fn tdm() -> TestResult {
    use programs::tdm;
    // 4 slots of 16 bits: BCLK GPIO 8, FSYNC GPIO 9, data GPIO 10.
    let program = tdm::tx(4, 16);
    let slots: Vec<u16> = (0..16u16).map(|i| 0x1111u16.wrapping_mul(i) ^ 0x8001).collect();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, out_base: 10, ..Pins::default() } });
        let lines = h.capture(vec![Probe::output(0), Probe::output(1), Probe::output(2)]);
        h.enable(1);
        // The decoder expects DSP mode A (data one bit after the frame sync):
        // the host starts the data one bit late, then a frame of padding.
        let mut bits = vec![false];
        bits.extend(slots.iter().flat_map(|&s| (0..16).rev().map(move |i| s >> i & 1 == 1)));
        bits.resize(20 * 16, false);
        let words: Vec<u32> = bits.chunks(16).map(|c| c.iter().fold(0u32, |w, &b| w << 1 | u32::from(b)) << 16).collect();
        h.feed(0, &words, |_| {});
        h.ticks(6 * 64 * 2);
        // BCLK = clk / 2: 48 kHz frames of 4 x 16 bits at 6.144 Msamples/s.
        let got = Sigrok::decode("tdm", &lines.borrow(), 6_144_000, "tdm_audio:clock=0:frame=1:data=2:bps=16:channels=4", "tdm_audio");
        let expected: Vec<String> = slots.iter().enumerate().map(|(i, s)| format!("Channel {}: {s:04x}", i % 4 + 1)).collect();
        assert_eq!(got[..16], expected);
    })
}
