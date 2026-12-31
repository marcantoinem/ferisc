//! FIFOs linked between state machines.

use crate::bench::*;

/// Adds one to every word: pull, increment, push. Its TX FIFO is fed by
/// the RX FIFO of state machine `source`.
#[program(shift(tx_link = source))]
fn linked_increment(source: u8) {
    pull();
    x = !osr;
    if dec(x) {} // x = !osr - 1
    isr = !x; // osr + 1
    push();
}

#[test]
fn fifo_link_between_two_machines() -> TestResult {
    // Host -> SM0 -> SM1 -> host: SM0 echoes into its RX FIFO, which feeds
    // the TX FIFO of SM1, and SM1 adds one.
    let first = echo();
    let second = linked_increment(0).relocated_by_words(first.len() as u8);
    assert_eq!(second.config.shift.tx_link, Some(0));
    assert_eq!(
        second.registers(0, Pins::default()).shiftctrl >> 4 & 7,
        0b001,
        "SHIFTCTRL[6:4]"
    );
    Harness::with_chip(|mut h| {
        h.load(&first);
        h.load(&second);
        h.configure(0, &first, SmSetup::default());
        // SM1 runs 16 times slower: the words queue up in both FIFOs.
        h.configure(
            1,
            &second,
            SmSetup {
                clkdiv: 15,
                ..SmSetup::default()
            },
        );
        h.exec(1, u16::from(second.origin)); // jmp to its code
        assert_eq!(h.read(Reg::shiftctrl(1)) >> 4 & 7, 0b001);
        h.enable(0b11);

        let words: Vec<u32> = (0..40u32)
            .map(|i| i.wrapping_mul(0x9E37_79B9) | 1)
            .collect();
        let mut got = Vec::new();
        for chunk in words.chunks(4) {
            h.write_burst(Reg::txf(0), chunk);
            h.ticks(400);
            assert_eq!(
                h.read(Reg::FSTAT) & 1 << 8,
                1 << 8,
                "RX FIFO of SM0 drained by the link"
            );
            got.extend(h.read_burst(Reg::rxf(1), chunk.len()));
        }
        let expected: Vec<u32> = words.iter().map(|w| w.wrapping_add(1)).collect();
        assert_eq!(got, expected, "every word once, in order");
        assert_eq!(
            h.read(Reg::FSTAT) & 0x0F00_0F00,
            0x0F00_0F00,
            "all FIFOs empty at the end"
        );

        // Back-pressure: with SM1 stopped, 8 words fill its TX FIFO, 8 more
        // stay in the RX FIFO of SM0, and SM0 stalls on the next push.
        h.enable(0b01);
        for burst in 0..3 {
            h.write_burst(Reg::txf(0), &[burst; 8]);
            h.ticks(200);
        }
        let fstat = h.read(Reg::FSTAT);
        assert_eq!(fstat & 1 << 17, 1 << 17, "TX FIFO of SM1 full");
        assert_eq!(fstat & 1, 1, "RX FIFO of SM0 full");
        assert_eq!(
            h.read(Reg::rxf(0)),
            1,
            "a host read of the linked FIFO shows its oldest word"
        );
        assert_eq!(h.read(Reg::rxf(0)), 1, "and does not remove it");
        // A host write to the linked TX FIFO is ignored.
        h.enable(0b11);
        h.write(Reg::txf(1), 0xDEAD_BEEF);
        let mut rest = Vec::new();
        for _ in 0..3 {
            h.ticks(3000);
            rest.extend(h.read_burst(Reg::rxf(1), 8));
        }
        let expected: Vec<u32> = [0u32, 1, 2]
            .iter()
            .flat_map(|&burst| [burst + 1; 8])
            .collect();
        assert_eq!(rest, expected, "nothing lost or added under back-pressure");
        assert_eq!(h.read(Reg::FSTAT) & 0x0F00_0F00, 0x0F00_0F00);
    })
}

#[test]
fn fifo_link_both_ways() -> TestResult {
    // SM2 and SM3 linked in both directions pass one word round and round:
    // each adds one, so the word counts the hops.
    let from_3 = linked_increment(3);
    let from_2 = linked_increment(2);
    Harness::with_chip(|mut h| {
        h.load(&from_3);
        h.configure(2, &from_3, SmSetup::default());
        h.configure(3, &from_2, SmSetup::default());
        // Seed: with the link off, the host puts one word in the TX FIFO of SM2.
        let linked = from_3.registers(0, Pins::default()).shiftctrl;
        h.write(Reg::shiftctrl(2), linked & !(1 << 4));
        h.write(Reg::txf(2), 100);
        h.write(Reg::shiftctrl(2), linked);
        h.enable(0b1100);
        h.ticks(500);
        // Without the links the word stops in the next RX FIFO it reaches.
        h.write(Reg::shiftctrl(2), 0b1100);
        h.write(Reg::shiftctrl(3), 0b1100);
        h.ticks(50);
        let empty = h.read(Reg::FSTAT) >> 10 & 3;
        assert!(
            empty == 0b01 || empty == 0b10,
            "the word is in one RX FIFO: {empty:02b}"
        );
        let hops = h.read(Reg::rxf(2)).max(h.read(Reg::rxf(3)));
        assert!(hops > 130, "the word went round: {hops}");
        assert_eq!(
            h.read(Reg::FSTAT) & 0x0F00_0F00,
            0x0F00_0F00,
            "one word only"
        );
    })
}

#[test]
fn fifo_link_chain_of_four() -> TestResult {
    // Host -> SM0 -> SM1 -> SM2 -> SM3 -> host: each state machine takes
    // its words from the one before it and adds one.
    let first = echo();
    let next: Vec<_> = (0..3u8)
        .map(|source| linked_increment(source).relocated_by_words(first.len() as u8))
        .collect();
    Harness::with_chip(|mut h| {
        h.load(&first);
        h.load(&next[0]);
        h.configure(0, &first, SmSetup::default());
        for (sm, program) in (1..).zip(&next) {
            h.configure(sm, program, SmSetup::default());
            h.exec(sm, u16::from(program.origin));
        }
        h.enable(0b1111);
        let words: Vec<u32> = (0..24u32)
            .map(|i| i.wrapping_mul(0x0101_0101) ^ 0x8000_0000)
            .collect();
        let mut got = Vec::new();
        for chunk in words.chunks(8) {
            h.write_burst(Reg::txf(0), chunk);
            h.ticks(300);
            got.extend(h.read_burst(Reg::rxf(3), chunk.len()));
        }
        let expected: Vec<u32> = words.iter().map(|w| w.wrapping_add(3)).collect();
        assert_eq!(got, expected, "three hops, in order");
        assert_eq!(
            h.read(Reg::FSTAT) & 0x0F00_0F00,
            0x0F00_0F00,
            "all FIFOs empty at the end"
        );
    })
}

#[test]
fn fifo_link_one_source_two_takers() -> TestResult {
    // The RX FIFO of SM0 feeds the TX FIFOs of SM2 and SM3: both get every
    // word, and a word moves only when both have room.
    let first = echo();
    let taker = linked_increment(0).relocated_by_words(first.len() as u8);
    Harness::with_chip(|mut h| {
        h.load(&first);
        h.load(&taker);
        h.configure(0, &first, SmSetup::default());
        for sm in [2, 3] {
            h.configure(sm, &taker, SmSetup::default());
            h.exec(sm, u16::from(taker.origin));
        }
        // SM3 stopped: its TX FIFO fills, then nothing moves.
        let depth = Chip::FIFO_WORD_COUNTS[3];
        let words: Vec<u32> = (1..=3 * depth).collect();
        h.enable(0b0101);
        for burst in words.chunks(8) {
            h.write_burst(Reg::txf(0), burst);
            h.ticks(300);
        }
        // SM2 saw as many words as SM3 has room for: a full TX FIFO of
        // SM3, the same words through SM2 into its RX FIFO, as deep.
        let fstat = h.read(Reg::FSTAT);
        assert_eq!(fstat & 1 << 19, 1 << 19, "TX FIFO of SM3 full");
        assert_eq!(fstat & 1 << 2, 1 << 2, "RX FIFO of SM2 full");
        let mut got = [h.read_burst(Reg::rxf(2), depth as usize), Vec::new()];
        h.ticks(300);
        assert_eq!(
            h.read(Reg::FSTAT) & 1 << 10,
            1 << 10,
            "SM2 got nothing more while SM3 is full"
        );
        // With SM3 running both get all the words.
        h.enable(0b1101);
        for _ in 0..3 {
            h.ticks(300);
            got[0].extend(h.read_burst(Reg::rxf(2), depth as usize));
            got[1].extend(h.read_burst(Reg::rxf(3), depth as usize));
        }
        got[0].truncate(words.len()); // the last burst found the FIFO empty
        let expected: Vec<u32> = words.iter().map(|w| w + 1).collect();
        assert_eq!(got[0], expected, "SM2 got every word once");
        assert_eq!(got[1], expected, "SM3 got every word once");
    })
}

#[test]
fn fifo_link_to_its_own_fifo() -> TestResult {
    // The TX FIFO of SM1 is fed by its own RX FIFO: what it pushes comes
    // back to it, through 16 words of queue.
    let program = code! {
        shift(tx_link = 1);
        out_count = 4;
        // Pushes 16 words (15 down to 0) without pulling any: more than
        // one FIFO holds.
        x = 15;
        for _ in 0..=x {
            isr = x;
            push();
        }
        // Then pulls them back, in order, and shows them on GPIO 8 to 11.
        loop {
            pull();
            shift_out(pins, 4);
        }
    };
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(
            1,
            &program,
            SmSetup {
                clkdiv: 3,
                pins: Pins {
                    out_base: 8,
                    ..Pins::default()
                },
            },
        );
        h.enable(0b0010);
        let mut seen = vec![0];
        for _ in 0..800 {
            h.ticks(1);
            let value = u32::from(h.uo() & 15);
            if seen.last() != Some(&value) {
                seen.push(value);
            }
        }
        let expected: Vec<u32> = std::iter::once(0).chain((0..16).rev()).collect();
        assert_eq!(seen, expected, "16 words queued and returned in order");
        assert_eq!(
            h.read(Reg::FSTAT) & 0x0200_0200,
            0x0200_0200,
            "both FIFOs of SM1 empty again"
        );
    })
}
