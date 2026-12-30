//! The words of a rule.

use super::edge::EdgeKind;
use super::operator::Operator;
use std::fmt;

/// One word of a rule; it prints as an error message quotes it.
#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Word(String),
    /// A pin with an edge: `cs-`, `sck+`, `gpio8*`.
    Edge(String, EdgeKind),
    Number(f64),
    Operator(Operator),
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Word(word) => write!(f, "'{word}'"),
            Token::Edge(pin, kind) => write!(f, "'{pin}{}'", kind.as_symbol()),
            Token::Number(number) => write!(f, "{number}"),
            Token::Operator(operator) => write!(f, "'{}'", operator.as_symbol()),
        }
    }
}
