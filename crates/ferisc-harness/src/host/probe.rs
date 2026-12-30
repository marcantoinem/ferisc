//! What one channel of a recording shows.

use crate::Chip;

/// The level of one pad, or of a line the test derives from several.
pub struct Probe<'a>(Box<dyn Fn(&Chip<'_>) -> bool + 'a>);

impl<'a> Probe<'a> {
    pub fn new(level: impl Fn(&Chip<'_>) -> bool + 'a) -> Self {
        Probe(Box::new(level))
    }

    /// As [`Chip::output`].
    pub fn output(n: u8) -> Self {
        Self::new(move |chip| chip.output(n))
    }

    /// As [`Chip::input`].
    pub fn input(n: u8) -> Self {
        Self::new(move |chip| chip.input(n))
    }

    /// As [`Chip::line`].
    pub fn line(n: u8) -> Self {
        Self::new(move |chip| chip.line(n))
    }

    /// As [`Chip::pad`].
    pub fn pad(n: u8) -> Self {
        Self::new(move |chip| chip.pad(n))
    }

    pub fn level(&self, chip: &Chip<'_>) -> bool {
        (self.0)(chip)
    }
}
