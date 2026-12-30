//! The integers a program is built from.

/// A build-time integer operand: any primitive integer, or a `bool`.
///
/// # Guarantees
///
/// - A `bool` counts as 0 or 1.
/// - Reading the value twice gives the same integer.
pub trait Value: Copy {
    /// `None` when negative.
    fn value(self) -> Option<u64>;
}

macro_rules! value {
    ($($t:ty),*) => {$(
        impl Value for $t {
            fn value(self) -> Option<u64> {
                u64::try_from(self).ok()
            }
        }
    )*};
}
value!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, bool);
