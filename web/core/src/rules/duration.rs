//! Times of the run.

use std::fmt;

/// The chip's clock.
pub const CYCLES_PER_US: f64 = 60.0;

/// What a rounding forgives of the arithmetic before it.
const ROUNDING_SLACK: f64 = 1e-9;

/// A time as a count of system clock cycles. It prints for a person: in ns
/// under a microsecond, else in µs or ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Duration {
    cycles: f64,
}

impl Duration {
    pub fn from_cycles(cycles: f64) -> Self {
        Duration { cycles }
    }

    pub fn to_microseconds(self) -> f64 {
        self.cycles / CYCLES_PER_US
    }

    /// `a..b`, with the unit once when both have the same.
    pub fn to_range_text(self, end: Duration) -> String {
        let (from, to) = (self.to_string(), end.to_string());
        match (from.rsplit_once(' '), to.rsplit_once(' ')) {
            (Some((number, unit)), Some((_, to_unit))) if unit == to_unit => {
                format!("{number}..{to}")
            }
            _ => format!("{from}..{to}"),
        }
    }

    /// A lower bound of a rule that this time keeps: rounded down to whole
    /// ns under a microsecond, else to hundredths of a µs.
    pub fn to_lower_bound(self) -> String {
        self.to_rounded(|number| (number + ROUNDING_SLACK).floor())
    }

    /// An upper bound that this time keeps, rounded up likewise.
    pub fn to_upper_bound(self) -> String {
        self.to_rounded(|number| (number - ROUNDING_SLACK).ceil())
    }
}

impl Duration {
    fn to_rounded(self, round: fn(f64) -> f64) -> String {
        let ns = self.cycles * 1000.0 / CYCLES_PER_US;
        match ns < 1000.0 {
            true => format!("{}ns", round(ns)),
            false => format!(
                "{}us",
                without_zeros(&format!("{:.2}", round(ns / 10.0) / 100.0))
            ),
        }
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let us = self.to_microseconds();
        match us.abs() {
            ..1.0 => write!(
                f,
                "{} ns",
                format!("{:.1}", us * 1000.0).trim_end_matches(".0")
            ),
            ..1000.0 => write!(f, "{} µs", without_zeros(&format!("{us:.3}"))),
            _ => write!(f, "{} ms", without_zeros(&format!("{:.3}", us / 1000.0))),
        }
    }
}

/// A number with a decimal point, without the zeros that end it.
fn without_zeros(number: &str) -> &str {
    number.trim_end_matches('0').trim_end_matches('.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unit_follows_the_size() {
        let texts =
            [10.0, 12.0, 80.0, 60_000.0].map(|cycles| Duration::from_cycles(cycles).to_string());
        assert_eq!(texts, ["166.7 ns", "200 ns", "1.333 µs", "1 ms"]);
    }

    #[test]
    fn a_range_says_a_shared_unit_once() {
        let range = |a, b| Duration::from_cycles(a).to_range_text(Duration::from_cycles(b));
        assert_eq!(range(10.0, 12.0), "166.7..200 ns");
        assert_eq!(range(12.0, 120.0), "200 ns..2 µs");
    }

    #[test]
    fn a_bound_is_rounded_away_from_the_time() {
        let lower = [24.0, 128.0].map(|cycles| Duration::from_cycles(cycles).to_lower_bound());
        assert_eq!(lower, ["400ns", "2.13us"]);
        let upper = [56.0, 123.0, 240.0, 8040.0]
            .map(|cycles| Duration::from_cycles(cycles).to_upper_bound());
        assert_eq!(upper, ["934ns", "2.05us", "4us", "134us"]);
    }
}
