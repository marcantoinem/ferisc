//! The SPI port at every SCK speed, in single and quad mode.

use crate::bench::*;

/// Every SCK speed from clk down to clk / 7, on both halves of the clock
/// period, single and quad.
fn spi_timings() -> impl Iterator<Item = (SpiTiming, bool)> {
    (1..=7).flat_map(|half| {
        (0..2).flat_map(move |offset| {
            [false, true].map(move |quad| (SpiTiming { sck_half_ticks: half, start_half_ticks: offset }, quad))
        })
    })
}

#[test]
fn host_port_at_every_sck_speed() -> TestResult {
    let program = echo();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(1, &program, SmSetup::default());
        h.enable(0b10);
        let mut seed = 0x1234_5678u32;
        let mut random = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed
        };
        for (spi, quad) in spi_timings() {
            h.set_quad(quad);
            h.set_spi_timing(spi);
            let what = format!("{spi:?}, quad {quad}");
            assert_eq!(h.read(Reg::ID), Chip::ID, "{what}");
            // Registers in a burst, there and back.
            // (Not the FIFO link bit: it would take an RX FIFO from the host.)
            let config: Vec<u32> = (0..3).map(|_| random() & !(1 << 4)).collect();
            h.write_burst(Reg::clkdiv(2), &config);
            let masks = [0x00FF_FFFF, 0x003F_FFFF, 0x001F_1F7F];
            let expected: Vec<u32> = config.iter().zip(masks).map(|(c, m)| c & m).collect();
            assert_eq!(h.read_burst(Reg::clkdiv(2), 3), expected, "{what}");
            // Program memory of state machine 3, a page in one burst.
            let code: Vec<u32> = (0..32).map(|_| random() & 0xFFFF).collect();
            h.write(Reg::IMEM_PAGE, 0x83);
            h.write_burst(0, &code);
            assert_eq!(h.read_burst(0, 32), code, "{what}");
            h.write(Reg::IMEM_PAGE, 0xF0);
            // FIFOs: a burst in, one word at a time and a burst out.
            let words: Vec<u32> = (0..8).map(|_| random()).collect();
            h.write_burst(Reg::txf(1), &words);
            h.ticks(40);
            assert_eq!(h.read(Reg::rxf(1)), words[0], "{what}");
            assert_eq!(h.read_burst(Reg::rxf(1), 7), &words[1..], "{what}");
            assert_eq!(
                h.read(Reg::FSTAT) & (1 << 9),
                1 << 9,
                "{what}: RX FIFO 1 empty"
            );
            h.set_spi_timing(SpiTiming::default());
            h.set_quad(false);
        }
        assert_eq!(
            h.read(Reg::FDEBUG) & 0x000F_000F,
            0,
            "no word lost or read twice"
        );
    })
}

#[test]
fn a_fifo_word_is_read_when_its_first_bit_is() -> TestResult {
    let program = echo();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        h.enable(0b1);
        // RX underflow and TX overflow flags.
        let lost = |h: &mut Harness<'_>| h.read(Reg::FDEBUG) & 0x000F_000F;
        for (spi, quad) in spi_timings() {
            h.set_quad(quad);
            h.set_spi_timing(spi);
            let what = format!("{spi:?}, quad {quad}");
            let edge = if quad { 4 } else { 1 };
            h.write_burst(Reg::txf(0), &[0xA000_0001, 0x5000_0002, 0xC000_0003]);
            h.ticks(40);
            // Command and dummy edges only: the port has the first word
            // ready, and the FIFO keeps it.
            h.spi_begin(false, Reg::rxf(0));
            h.spi_end();
            // First bit (nibble) only: the word is read.
            h.spi_begin(false, Reg::rxf(0));
            assert_eq!(h.spi_periods(0, 1), 0xA000_0001 >> (32 - edge), "{what}");
            h.spi_end();
            // A whole word: the next one was made ready, and stays.
            assert_eq!(h.read(Reg::rxf(0)), 0x5000_0002, "{what}");
            assert_eq!(h.read(Reg::FSTAT) & (1 << 8), 0, "{what}: a word left");
            assert_eq!(h.read(Reg::rxf(0)), 0xC000_0003, "{what}");
            assert_eq!(
                h.read(Reg::FSTAT) & (1 << 8),
                1 << 8,
                "{what}: RX FIFO 0 empty"
            );
            assert_eq!(lost(&mut h), 0, "{what}");
            // Empty: an aborted read does not count as an underflow, a
            // read does.
            h.spi_begin(false, Reg::rxf(0));
            h.spi_end();
            assert_eq!(lost(&mut h), 0, "{what}");
            assert_eq!(h.read(Reg::rxf(0)), 0, "{what}");
            assert_eq!(lost(&mut h), 1, "{what}: RX underflow on SM0");
            h.write(Reg::FDEBUG, 1);
            h.set_spi_timing(SpiTiming::default());
            h.set_quad(false);
        }
    })
}

#[test]
fn host_quad_mode() -> TestResult {
    let program = echo();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(3, &program, SmSetup::default());
        h.set_quad(true);
        let start = h.cycle();
        assert_eq!(h.read(Reg::ID), Chip::ID);
        // The command byte goes on 4 lanes too: 2 + 6 dummy + 8 SCK
        // cycles at the speed of the system clock, plus the CS edges.
        let cycles = (h.cycle() - start) as usize - SpiTiming::CS_HIGH_CYCLES;
        assert_eq!(cycles, 2 + 6 + 8 + 1, "a one-word quad read");
        assert_eq!(h.read(Reg::HOST_CFG), 1);
        h.write(Reg::clkdiv(0), 0x1234);
        assert_eq!(h.read(Reg::clkdiv(0)), 0x1234);
        let words: Vec<u32> = (0..40u32).map(|i| i.wrapping_mul(0x9E37_79B9)).collect();
        h.enable(0b1000);
        // Streams in bursts of 8 words (the FIFOs are 8 deep).
        for chunk in words.chunks(8) {
            h.write_burst(Reg::txf(3), chunk);
            h.ticks(20);
            assert_eq!(h.read_burst(Reg::rxf(3), chunk.len()), chunk);
        }
        // GPIO12..14 come back once quad mode is off.
        h.set_quad(false);
        assert_eq!(h.read(Reg::HOST_CFG), 0);
        assert_eq!(h.read(Reg::ID), Chip::ID);
    })
}
