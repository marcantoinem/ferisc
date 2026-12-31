use super::{Builder, Value};

/// The instruction just emitted, to give it a side-set value or a delay.
/// [`Builder::finish`] reports a value that does not fit.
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

    /// Marks a jump that [`Builder::finish`] removes when it cannot be reached
    /// or only goes to the next instruction.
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
