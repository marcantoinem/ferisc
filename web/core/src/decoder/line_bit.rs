//! One bit of a line.

use crate::trace::CycleSpan;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineBit {
    pub span: CycleSpan,
    /// 0 or 1.
    pub value: u32,
}
