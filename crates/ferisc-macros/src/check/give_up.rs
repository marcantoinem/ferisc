//! The end of a check that cannot tell.

/// The check cannot decide this program: leave it to the build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GiveUp;

pub type Eval<T> = Result<T, GiveUp>;
