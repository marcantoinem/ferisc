//! The options of an instruction.

use super::{Builder, Value};

/// The instruction just emitted, to give it a side-set value or a delay.
///
/// # Guarantees
///
/// A value that does not fit is reported by [`Builder::finish`].
pub struct Emitted<'a> {
    builder: &'a mut Builder,
    index: usize,
}

impl Emitted<'_> {
    /// Value written to the SIDE pins when the instruction starts.
    pub fn side(self, value: impl Value) -> Self {
        let side = self.builder.byte(value, "side value");
        self.builder.item_mut(self.index).side = Some(side);
        self
    }

    /// Steps to wait after the instruction completes.
    pub fn delay(self, steps: impl Value) -> Self {
        let delay_steps = self.builder.byte(steps, "delay");
        self.builder.item_mut(self.index).delay_steps = delay_steps;
        self
    }

    /// Marks a jump as plumbing: [`Builder::finish`] removes it when it only
    /// reaches the instruction that would run next anyway, or cannot be reached.
    pub fn synthetic(self) -> Self {
        self.builder.item_mut(self.index).synthetic = true;
        self
    }
}

impl<'a> Emitted<'a> {
    pub(crate) fn new(builder: &'a mut Builder, index: usize) -> Emitted<'a> {
        Emitted { builder, index }
    }
}
