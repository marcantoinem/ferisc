//! Jump targets.

/// A position in the program, bound at most once with
/// [`Builder::bind`](super::Builder::bind).
///
/// # Assumptions
///
/// A label is used with the builder that made it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Label(usize);

impl Label {
    pub(crate) fn from_index(index: usize) -> Label {
        Label(index)
    }

    pub(crate) fn as_index(self) -> usize {
        self.0
    }
}
