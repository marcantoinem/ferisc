//! What a rule compares.

use super::duration::CYCLES_PER_US;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantityKind {
    /// How many edges.
    Count,
    /// Time between two edges.
    Time,
}

/// A number of a rule.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quantity {
    /// Cycles for a time, the period of a rate; else a count.
    pub amount: f64,
    /// It was a rate: a higher one is a shorter time.
    pub is_rate: bool,
}

impl Quantity {
    pub fn plain(amount: f64) -> Self {
        Quantity {
            amount,
            is_rate: false,
        }
    }

    /// A time or a rate in `unit`, cycles when it is empty; `None` when it is
    /// no unit.
    pub fn from_unit(number: f64, unit: &str) -> Option<Self> {
        let rate = |period_cycles| Quantity {
            amount: period_cycles,
            is_rate: true,
        };
        match unit {
            "" | "c" | "cy" | "cyc" | "cycle" | "cycles" => Some(Quantity::plain(number)),
            "ps" => Some(Quantity::plain(number * CYCLES_PER_US / 1e6)),
            "ns" => Some(Quantity::plain(number * CYCLES_PER_US / 1e3)),
            "us" | "µs" | "μs" => Some(Quantity::plain(number * CYCLES_PER_US)),
            "ms" => Some(Quantity::plain(number * CYCLES_PER_US * 1e3)),
            "s" => Some(Quantity::plain(number * CYCLES_PER_US * 1e6)),
            "hz" | "bps" | "baud" => Some(rate(CYCLES_PER_US * 1e6 / number)),
            "khz" | "kbps" | "kbaud" => Some(rate(CYCLES_PER_US * 1e3 / number)),
            "mhz" | "mbps" | "mbaud" => Some(rate(CYCLES_PER_US / number)),
            _ => None,
        }
    }
}
