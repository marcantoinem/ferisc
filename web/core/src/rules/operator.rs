//! The symbols between the words of a rule.

use super::edge::EdgeKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    AtLeast,
    AtMost,
    Above,
    Below,
    Equal,
    Arrow,
    Range,
    PlusMinus,
    Percent,
    Plus,
    Minus,
    Star,
}

/// Every spelling, a longer one before those it starts with.
pub const SPELLINGS: [(&str, Operator); 16] = [
    (">=", Operator::AtLeast),
    ("<=", Operator::AtMost),
    ("->", Operator::Arrow),
    ("..", Operator::Range),
    ("==", Operator::Equal),
    ("≥", Operator::AtLeast),
    ("≤", Operator::AtMost),
    ("→", Operator::Arrow),
    (">", Operator::Above),
    ("<", Operator::Below),
    ("=", Operator::Equal),
    ("±", Operator::PlusMinus),
    ("%", Operator::Percent),
    ("+", Operator::Plus),
    ("-", Operator::Minus),
    ("*", Operator::Star),
];

impl Operator {
    pub fn as_symbol(self) -> &'static str {
        match self {
            Operator::AtLeast => ">=",
            Operator::AtMost => "<=",
            Operator::Above => ">",
            Operator::Below => "<",
            Operator::Equal => "=",
            Operator::Arrow => "->",
            Operator::Range => "..",
            Operator::PlusMinus => "±",
            Operator::Percent => "%",
            Operator::Plus => "+",
            Operator::Minus => "-",
            Operator::Star => "*",
        }
    }

    /// The edge that the symbol names after a pin.
    pub fn to_edge_kind(self) -> Option<EdgeKind> {
        match self {
            Operator::Plus => Some(EdgeKind::Rise),
            Operator::Minus => Some(EdgeKind::Fall),
            Operator::Star => Some(EdgeKind::Any),
            _ => None,
        }
    }
}
