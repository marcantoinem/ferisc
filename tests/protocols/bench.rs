//! What every protocol test starts from: the programs, a chip on its harness,
//! and recordings to read.
//!
//! Some tests also hand their pins to sigrok's protocol decoders
//! ([`Sigrok`]), which share no code with ferisc or with the device models
//! here: the same lines, read by an independent implementation of the
//! protocol. The other decoders are in tests/sigrok.rs.

pub(crate) use ferisc::config::Pins;
pub(crate) use ferisc::{instr, programs};
pub(crate) use ferisc_harness::{BitOrder, CanFrame, Chip, Crc, Harness, JoybusPad, LineCode, MdioFrame, MdioPhy, Probe, Reg, Sigrok, SmSetup, TapState};
pub(crate) use marlin::spade::prelude::*;
pub(crate) use std::cell::RefCell;
pub(crate) use std::rc::Rc;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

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
