//! What a rule allows.

use super::duration::Duration;
use super::quantity::QuantityKind;

/// What a comparison forgives of the arithmetic before it.
const SLACK: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bound {
    /// Cycles, or a count.
    pub amount: f64,
    /// The bound itself is out.
    pub is_strict: bool,
}

/// The amounts from `min` to `max`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limit {
    pub min: Option<Bound>,
    pub max: Option<Bound>,
}

impl Bound {
    pub fn inclusive(amount: f64) -> Self {
        Bound {
            amount,
            is_strict: false,
        }
    }
}

impl Limit {
    /// From the lower to the higher of two amounts, both allowed.
    pub fn between(a: f64, b: f64) -> Self {
        Limit {
            min: Some(Bound::inclusive(a.min(b))),
            max: Some(Bound::inclusive(a.max(b))),
        }
    }

    pub fn holds(&self, amount: f64) -> bool {
        self.min.is_none_or(|min| match min.is_strict {
            true => amount > min.amount,
            false => amount >= min.amount - SLACK,
        }) && self.max.is_none_or(|max| match max.is_strict {
            true => amount < max.amount,
            false => amount <= max.amount + SLACK,
        })
    }

    /// The limit as an error message says it.
    pub fn to_text(self, kind: QuantityKind) -> String {
        match (self.min, self.max) {
            (Some(min), Some(max)) if (min.amount - max.amount).abs() < SLACK => {
                format!("= {}", amount_text(min, kind))
            }
            (Some(min), Some(max)) => range_text(min, max, kind),
            (Some(min), None) if min.is_strict => format!("> {}", amount_text(min, kind)),
            (Some(min), None) => format!("≥ {}", amount_text(min, kind)),
            (None, Some(max)) if max.is_strict => format!("< {}", amount_text(max, kind)),
            (None, Some(max)) => format!("≤ {}", amount_text(max, kind)),
            (None, None) => "anything".to_string(),
        }
    }
}

fn range_text(min: Bound, max: Bound, kind: QuantityKind) -> String {
    match kind {
        QuantityKind::Count => format!("{}..{}", min.amount, max.amount),
        QuantityKind::Time => {
            Duration::from_cycles(min.amount).to_range_text(Duration::from_cycles(max.amount))
        }
    }
}

fn amount_text(bound: Bound, kind: QuantityKind) -> String {
    match kind {
        QuantityKind::Count => bound.amount.to_string(),
        QuantityKind::Time => Duration::from_cycles(bound.amount).to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strict_bound_is_out() {
        let above = |is_strict| Limit {
            min: Some(Bound {
                amount: 10.0,
                is_strict,
            }),
            max: None,
        };
        assert!(above(false).holds(10.0));
        assert!(!above(true).holds(10.0));
        let below = |is_strict| Limit {
            min: None,
            max: Some(Bound {
                amount: 10.0,
                is_strict,
            }),
        };
        assert!(below(false).holds(10.0));
        assert!(!below(true).holds(10.0));
    }

    #[test]
    fn a_limit_says_what_it_needs() {
        let strict = Some(Bound {
            amount: 60.0,
            is_strict: true,
        });
        let inclusive = Some(Bound::inclusive(60.0));
        let cases = [
            (
                Limit {
                    min: strict,
                    max: None,
                },
                "> 1 µs",
            ),
            (
                Limit {
                    min: inclusive,
                    max: None,
                },
                "≥ 1 µs",
            ),
            (
                Limit {
                    min: None,
                    max: strict,
                },
                "< 1 µs",
            ),
            (
                Limit {
                    min: None,
                    max: inclusive,
                },
                "≤ 1 µs",
            ),
            (Limit::between(60.0, 60.0), "= 1 µs"),
            (Limit::between(120.0, 60.0), "1..2 µs"),
        ];
        for (limit, text) in cases {
            assert_eq!(limit.to_text(QuantityKind::Time), text);
        }
        assert_eq!(
            Limit::between(2.0, 3.0).to_text(QuantityKind::Count),
            "2..3"
        );
    }
}
