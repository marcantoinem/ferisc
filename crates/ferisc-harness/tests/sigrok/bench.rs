//! What every module starts from: the programs, a chip on its harness.

pub(crate) use ferisc::config::Pins;
pub(crate) use ferisc::{instr, programs};
pub(crate) use ferisc_harness::{CanFrame, Chip, Crc, Harness, MdioPhy, Probe, Reg, Sigrok, SmSetup};
pub(crate) use std::cell::RefCell;
pub(crate) use std::rc::Rc;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(crate) fn hex(bytes: &[u8]) -> Vec<String> {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}
