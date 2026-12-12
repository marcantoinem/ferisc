//! Helpers shared by the protocol tests: a fresh chip, recordings of its
//! pins, input pins to drive, and FIFO traffic from the host side.

pub(crate) use ferisc::config::Pins;
pub(crate) use ferisc::{instr, programs};
pub(crate) use ferisc_test::Chip;
pub(crate) use ferisc_test::coder::{LineCode, bytes_msb_first, crc, lsb_first, msb_first};
pub(crate) use ferisc_test::harness::{Harness, SmSetup, reg};
pub(crate) use marlin::spade::prelude::*;
pub(crate) use std::cell::RefCell;
pub(crate) use std::rc::Rc;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(crate) fn new_chip(runtime: &SpadeRuntime) -> Result<Harness<'_>, Box<dyn std::error::Error>> {
    Ok(Harness::new(runtime.create_model::<Chip>(
        &ferisc_test::harness::model_config(),
    )?))
}

/// Writes a TX FIFO word, waiting while that FIFO is full.
pub(crate) fn queue(h: &mut Harness<'_>, sm: u8, word: u32) {
    while h.read(reg::FSTAT) >> (16 + sm) & 1 == 1 {
        h.ticks(200);
    }
    h.write(reg::txf(sm), word);
}

/// Reads an RX FIFO word, waiting while that FIFO is empty.
pub(crate) fn receive(h: &mut Harness<'_>, sm: u8) -> u32 {
    let mut tries = 0;
    while h.read(reg::FSTAT) >> (8 + sm) & 1 == 1 {
        h.ticks(500);
        tries += 1;
        assert!(tries < 100_000, "nothing came from SM{sm}");
    }
    h.read(reg::rxf(sm))
}

/// Records `bit` of the outputs after every rising edge.
pub(crate) fn record(h: &mut Harness<'_>, bit: impl Fn(&Chip<'_>) -> bool + 'static) -> Rc<RefCell<Vec<bool>>> {
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| sink.borrow_mut().push(bit(chip))));
    samples
}

/// Runs of equal levels: (level, length in clocks).
pub(crate) fn runs(samples: &[bool]) -> Vec<(bool, usize)> {
    let mut runs: Vec<(bool, usize)> = Vec::new();
    for &s in samples {
        match runs.last_mut() {
            Some((level, n)) if *level == s => *n += 1,
            _ => runs.push((s, 1)),
        }
    }
    runs
}

pub(crate) fn with_chip(f: impl FnOnce(Harness<'_>)) -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    f(Harness::new(chip));
    Ok(())
}

/// Sets input GPIO `8 + n` (`ui_in` bit `3 + n`).
pub(crate) fn drive(chip: &mut Chip<'_>, n: u8, level: bool) {
    let bit = 1 << (3 + n);
    chip.ui_in = if level { chip.ui_in | bit } else { chip.ui_in & !bit };
}

pub(crate) fn out_pin(chip: &Chip<'_>, n: u8) -> bool {
    chip.uo_out >> n & 1 == 1
}

/// Queues `words` on TX FIFO `sm`, waiting while it is full; `idle` runs
/// after each word and on every wait (to drain an RX FIFO, for example).
pub(crate) fn feed(h: &mut Harness<'_>, sm: u8, words: &[u32], mut idle: impl FnMut(&mut Harness<'_>)) {
    for &w in words {
        while h.read(reg::FSTAT) >> (16 + sm) & 1 == 1 {
            h.ticks(20);
            idle(h);
        }
        h.write(reg::txf(sm), w);
        idle(h);
    }
}

/// Reads `n` words from an RX FIFO.
pub(crate) fn read_words(h: &mut Harness<'_>, sm: u8, n: usize) -> Vec<u32> {
    (0..n).map(|_| h.read(reg::rxf(sm))).collect()
}

/// Reads every word of RX FIFO `sm` into `into`.
pub(crate) fn drain(h: &mut Harness<'_>, sm: u8, into: &mut Vec<u32>) {
    while h.read(reg::FSTAT) >> (8 + sm) & 1 == 0 {
        into.push(h.read(reg::rxf(sm)));
    }
}

/// Loops output GPIO 8 back to input GPIO 8.
pub(crate) fn loopback(h: &mut Harness<'_>) {
    h.external = Some(Box::new(|chip, _| {
        let level = out_pin(chip, 0);
        drive(chip, 0, level);
    }));
}
