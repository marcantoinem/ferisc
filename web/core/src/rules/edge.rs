//! The edges that rules name.

use crate::trace::{LevelEdge, Row};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeKind {
    Rise,
    Fall,
    Any,
}

/// An edge of a pin: `cs-`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub row: Row,
    pub kind: EdgeKind,
}

impl EdgeKind {
    pub fn as_symbol(self) -> &'static str {
        match self {
            EdgeKind::Rise => "+",
            EdgeKind::Fall => "-",
            EdgeKind::Any => "*",
        }
    }

    pub fn is_kind_of(self, edge: LevelEdge) -> bool {
        match self {
            EdgeKind::Rise => edge.level == 1,
            EdgeKind::Fall => edge.level == 0,
            EdgeKind::Any => true,
        }
    }
}
