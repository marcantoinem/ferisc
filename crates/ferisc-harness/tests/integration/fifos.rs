//! The FIFOs as the host and the programs see them.

use crate::bench::*;

#[test]
fn x_y_loops_and_fifos() -> TestResult {
    // Pulls a count n, then n + 1 words, and pushes back the last one.
    let program = code! {
        loop {
            pull();
            shift_out(y, 32); // y = n
            for _ in 0..=y {
                pull();
                x = osr;
            }
            isr = x;
            push();
        }
    };
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        h.enable(1);
        h.write(Reg::txf(0), 2); // y = 2 => three words, keeps the last
        for w in [5u32, 7, 0xDEAD_BEEF] {
            h.write(Reg::txf(0), w);
        }
        h.ticks(50);
        assert_eq!(h.read(Reg::FSTAT) & (1 << 8), 0, "RX FIFO 0 has a word");
        assert_eq!(h.read(Reg::rxf(0)), 0xDEAD_BEEF);
        assert_eq!(h.read(Reg::FSTAT) & (1 << 8), 1 << 8, "pop emptied it");
    })
}

#[test]
fn fifo_order_and_capacity() -> TestResult {
    let program = echo();
    for sm in 0..4u8 {
        let depth = Chip::FIFO_WORD_COUNTS[sm as usize];
        let full_bit = 1 << (16 + sm);
        Harness::with_chip(|mut h| {
            h.load(&program);
            h.configure(sm, &program, SmSetup::default());
            for w in 0..depth - 1 {
                h.write(Reg::txf(sm), 100 + w);
            }
            assert_eq!(
                h.read(Reg::FSTAT) & full_bit,
                0,
                "TX FIFO {sm} not full yet"
            );
            for w in depth - 1..depth + 2 {
                h.write(Reg::txf(sm), 100 + w);
            }
            assert_ne!(h.read(Reg::FSTAT) & full_bit, 0, "TX FIFO {sm} full");
            assert_eq!(
                h.read(Reg::FDEBUG),
                1 << (16 + sm),
                "host wrote to the full TX FIFO {sm}"
            );
            h.enable(1 << sm);
            h.ticks(80);
            assert_eq!(h.read(Reg::FSTAT) & 0xF, 1 << sm, "RX FIFO {sm} full");
            // TX empties into RX (as deep) while the state machine drains it;
            // the words pushed while TX was full were dropped.
            let got: Vec<u32> = (0..depth).map(|_| h.read(Reg::rxf(sm))).collect();
            assert_eq!(got, (100..100 + depth).collect::<Vec<u32>>(), "SM{sm}");
            assert_eq!(h.read(Reg::rxf(sm)), 0, "empty RX FIFO {sm} reads 0");
        })?;
    }
    Ok(())
}

#[test]
fn fifo_stream_and_burst_reads() -> TestResult {
    let program = echo();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(2, &program, SmSetup::default());
        h.enable(0b100);
        let mut next = 0u32;
        // With the SM echoing, TX and RX together take 1.5 times a FIFO's
        // depth.
        let chunk = Chip::FIFO_WORD_COUNTS[2] * 3 / 2;
        for round in 0..8u32 {
            let words: Vec<u32> = (0..chunk).map(|i| round << 16 | i).collect();
            for &w in &words {
                h.write(Reg::txf(2), w);
            }
            h.ticks(200);
            if round % 2 == 0 {
                for &w in &words {
                    assert_eq!(h.read(Reg::rxf(2)), w, "word {next}");
                    next += 1;
                }
            } else {
                // Burst read: the FIFO address does not auto-increment.
                assert_eq!(
                    h.read_burst(Reg::rxf(2), chunk as usize),
                    words,
                    "burst from word {next}"
                );
                next += chunk;
            }
        }
        assert_eq!(h.read(Reg::FSTAT) & (1 << 10), 1 << 10, "RX FIFO 2 empty");
    })
}

#[test]
fn fifo_debug_flags() -> TestResult {
    let program = echo();
    let depth = Chip::FIFO_WORD_COUNTS[1];
    Harness::with_chip(|mut h| {
        assert_eq!(h.read(Reg::FDEBUG), 0);
        h.load(&program);
        h.configure(1, &program, SmSetup::default());
        // A read of an empty RX FIFO: the 0 is not data.
        assert_eq!(h.read(Reg::rxf(1)), 0);
        assert_eq!(h.read(Reg::FDEBUG), 1 << 1, "RX underflow on SM1");
        // A write to a full TX FIFO is dropped.
        for w in 0..=depth {
            h.write(Reg::txf(1), 100 + w);
        }
        assert_eq!(h.read(Reg::FDEBUG), 1 << 1 | 1 << 17, "TX overflow on SM1");
        h.write(Reg::FDEBUG, 1 << 1 | 1 << 17);
        assert_eq!(h.read(Reg::FDEBUG), 0, "write 1 to clear");
        // Echoing empties TX into RX, then `pull` waits on the empty TX FIFO.
        h.enable(0b10);
        h.ticks(100);
        assert_eq!(h.read(Reg::FDEBUG), 1 << 25, "TX stall on SM1");
        h.write(Reg::FDEBUG, 1 << 25);
        // One more word: RX is full, so `push` waits.
        h.write(Reg::txf(1), 200);
        h.ticks(50);
        assert_eq!(h.read(Reg::FDEBUG) & 1 << 9, 1 << 9, "RX stall on SM1");
        let got: Vec<u32> = (0..=depth).map(|_| h.read(Reg::rxf(1))).collect();
        let mut expected: Vec<u32> = (100..100 + depth).collect();
        expected.push(200);
        assert_eq!(got, expected, "nothing lost");
    })
}

#[test]
fn empty_read_keeps_a_word_pushed_meanwhile() -> TestResult {
    // Pushes all ones `x + 1` steps after pulling `x`: in the middle of the
    // host read that follows the enable, once the port has taken the word
    // to send (a few cycles after the command byte).
    let program = code! {
        pull();
        x = osr;
        for _ in 0..=x {}
        isr = !null;
        push();
        loop {}
    };
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        h.write(Reg::txf(0), 30);
        h.enable(0b1);
        assert_eq!(h.read(Reg::rxf(0)), 0, "empty when the read started");
        assert_eq!(h.read(Reg::FDEBUG) & 1, 1, "RX underflow on SM0");
        assert_eq!(
            h.read(Reg::rxf(0)),
            u32::MAX,
            "the word pushed during the read is still there"
        );
    })
}

#[test]
fn fifo_flush_on_restart() -> TestResult {
    let program = echo();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        for w in 0..20u32 {
            h.write(Reg::txf(0), w);
        }
        h.enable(0b1);
        h.ticks(20);
        h.enable(0);
        for w in 0..20u32 {
            h.write(Reg::txf(0), 50 + w);
        }
        h.restart(0b1, 0);
        h.ticks(10);
        let fstat = h.read(Reg::FSTAT);
        assert_eq!(
            fstat & (1 << 24 | 1 << 8),
            1 << 24 | 1 << 8,
            "both FIFOs of SM0 empty"
        );
        assert_eq!(h.read(Reg::rxf(0)), 0);
        // Still works after the flush.
        h.write(Reg::txf(0), 7);
        h.enable(0b1);
        h.ticks(50);
        assert_eq!(h.read(Reg::rxf(0)), 7);
    })
}

#[test]
fn push_if_full_at_the_threshold() -> TestResult {
    // Four bits per `in`, threshold 8: the second `in` reaches it exactly,
    // so each word holds two nibbles, never three.
    let program = code! {
        shift(push_threshold = 8);
        x = 15;
        loop {
            shift_in(x, 4);
            push().if_full();
        }
    };
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        h.enable(1);
        h.ticks(40);
        h.enable(0);
        let words: Vec<u32> = (0..3).map(|_| h.read(Reg::rxf(0))).collect();
        assert!(
            words.iter().all(|w| w.count_ones() == 8),
            "8 bits per word: {words:x?}"
        );
    })
}
