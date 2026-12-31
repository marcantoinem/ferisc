//! What every module starts from: the programs, a chip on its harness.

pub(crate) use ferisc::config::Pins;
pub(crate) use ferisc::{Program, code, instr, program, programs};
pub(crate) use ferisc_harness::{Chip, Harness, Reg, SmSetup, SpiTiming};
pub(crate) use marlin::{
    spade::prelude::*,
    verilator::tracing::{TraceFile, Waveform},
};
pub(crate) use std::cell::RefCell;
pub(crate) use std::rc::Rc;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Echo: pull a word, push it back.
pub(crate) fn echo() -> Program {
    code! {
        pull();
        isr = osr;
        push();
    }
}
