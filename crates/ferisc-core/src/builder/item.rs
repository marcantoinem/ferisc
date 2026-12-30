//! An instruction whose jump target is still a label.

use super::Label;
use crate::isa::{Cond, Op};

#[derive(Debug, Clone, Copy)]
pub enum Code {
    Op(Op),
    Jmp(Cond, Label),
}

#[derive(Debug, Clone, Copy)]
pub struct Item {
    pub code: Code,
    pub side: Option<u8>,
    pub delay_steps: u8,
    /// Inserted by a control-flow construct: dropped when it would do nothing.
    pub synthetic: bool,
    /// The source statement it comes from.
    pub statement: &'static str,
}

/// The label must end up at `address`.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub label: Label,
    pub address: usize,
    pub statement: &'static str,
}
