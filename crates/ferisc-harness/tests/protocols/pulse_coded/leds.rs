//! Addressable LEDs.

use crate::bench::*;

#[test]
fn ws2812_pixels() -> TestResult {
    use ferisc::programs::ws2812;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    let program = ws2812::tx(3, 4, 3);
    h.load(&program);
    // 8 clocks per step: a bit is 80 clocks, high for 24 (0) or 56 (1).
    h.configure(
        0,
        &program,
        SmSetup {
            clkdiv: 7,
            pins: Pins {
                side_base: 8,
                ..Pins::default()
            },
        },
    );
    let line = h.record(|chip| chip.uo_out & 1 == 1);
    h.enable(1);
    let colours = [(0xFF, 0x00, 0x80), (0x12, 0x34, 0x56), (0x00, 0x00, 0x00)];
    for &(r, g, b) in &colours {
        h.write(Reg::txf(0), ws2812::rgb(r, g, b));
    }
    h.ticks(3 * 24 * 80 + 2000);
    let expected: Vec<bool> = colours
        .iter()
        .flat_map(|&(r, g, b)| BitOrder::MsbFirst.to_word_bits(u32::from(g) << 16 | u32::from(r) << 8 | u32::from(b), 24))
        .collect();

    let samples = line.borrow();
    let first = samples.iter().position(|&s| s).expect("a first pulse");
    let pulses = runs(&samples[first..]);
    let mut bits = Vec::new();
    for (index, pair) in pulses.chunks(2).enumerate() {
        let (high, len) = pair[0];
        assert!(high);
        bits.push(match len {
            24 => false,
            56 => true,
            other => panic!("pulse {index}: {other} clocks high"),
        });
        if index + 1 < expected.len() {
            assert_eq!(len + pair[1].1, 80, "bit {index}: 80 clocks");
        } else {
            assert!(
                pair.len() == 1 || pair[1].1 > 1000,
                "the line rests low after the last bit"
            );
        }
    }
    assert_eq!(bits, expected);
    Ok(())
}

#[test]
fn ws2812_exact_800_khz() -> TestResult {
    // (3, 4, 3) steps of 7.5 clocks: every bit exactly 75 clocks (1.25 us).
    use ferisc::programs::ws2812;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let mut h = Harness::from_runtime(&runtime)?;
    let program = ws2812::tx(3, 4, 3);
    h.load(&program);
    let pins = Pins {
        side_base: 8,
        ..Pins::default()
    };
    h.configure_at(0, &program, 8_000_000, pins);
    assert_eq!(h.read(Reg::clkdiv(0)), 0x0080_0006);
    let line = h.record(|chip| chip.uo_out & 1 == 1);
    h.enable(1);
    let colours = [(0xFF, 0x00, 0x80), (0x12, 0x34, 0x56)];
    for &(r, g, b) in &colours {
        h.write(Reg::txf(0), ws2812::rgb(r, g, b));
    }
    h.ticks(2 * 24 * 75 + 2000);
    let expected: Vec<bool> = colours
        .iter()
        .flat_map(|&(r, g, b)| BitOrder::MsbFirst.to_word_bits(u32::from(g) << 16 | u32::from(r) << 8 | u32::from(b), 24))
        .collect();
    let samples = line.borrow();
    let first = samples.iter().position(|&s| s).expect("a first pulse");
    let pulses = runs(&samples[first..]);
    let mut bits = Vec::new();
    for (index, pair) in pulses.chunks(2).enumerate().take(expected.len()) {
        let (high, len) = pair[0];
        assert!(high);
        bits.push(match len {
            22 | 23 => false,
            52 | 53 => true,
            other => panic!("pulse {index}: {other} clocks high"),
        });
        if index + 1 < expected.len() {
            assert_eq!(len + pair[1].1, 75, "bit {index}: 75 clocks");
        }
    }
    assert_eq!(bits, expected);
    Ok(())
}

#[test]
fn sk6812_rgbw() -> TestResult {
    use programs::ws2812;
    let leds = [ws2812::rgbw(0x12, 0x34, 0x56, 0x78), ws2812::rgbw(0xFF, 0, 0x80, 1)];
    assert_eq!(leds[0], 0x3412_5678);
    let program = ws2812::tx_rgbw(3, 4, 3);
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { side_base: 8, ..Pins::default() } });
        let line = h.record(|chip| chip.output(0));
        for &w in &leds {
            h.write(Reg::txf(0), w);
        }
        h.enable(1);
        h.ticks(800);
        let r = runs(&line.borrow());
        let bits: Vec<bool> = r.iter().filter(|x| x.0).map(|x| x.1 == 7).collect();
        assert!(r.iter().filter(|x| x.0).all(|x| x.1 == 3 || x.1 == 7));
        let words: Vec<u32> = bits.chunks(32).map(|c| c.iter().fold(0, |w, &b| w << 1 | u32::from(b))).collect();
        assert_eq!(words, leds);
    })
}
