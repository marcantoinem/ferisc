//! Pieces of program.

use super::Builder;

/// What a `#[fragment]` function returns: its instructions, emitted where
/// a program calls it.
///
/// # Guarantees
///
/// The instructions come right after those already in the builder.
pub trait Fragment {
    fn emit(self, builder: &mut Builder);
}

impl<F: FnOnce(&mut Builder)> Fragment for F {
    fn emit(self, builder: &mut Builder) {
        self(builder)
    }
}
