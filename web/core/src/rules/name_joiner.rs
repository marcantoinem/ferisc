//! Pins written in several words.

use super::operator::Operator;
use super::token::Token;

/// The pins that take a number.
const NUMBERED: [&str; 5] = ["gpio", "irq", "uio", "uo", "ui"];

/// Joins the words of a pin into its one name: `GPIO 8 out` into `gpio8out`.
pub struct NameJoiner<'a> {
    rest: &'a [Token],
    /// Arrival Usage: the tokens so far, in the order of the rule.
    joined: Vec<Token>,
}

impl<'a> NameJoiner<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        NameJoiner {
            rest: tokens,
            joined: Vec::new(),
        }
    }

    pub fn join(mut self) -> Vec<Token> {
        while let Some(first) = self.rest.first() {
            let (token, count) = joined_name(self.rest).unwrap_or_else(|| (first.clone(), 1));
            self.joined.push(token);
            self.rest = &self.rest[count..];
        }
        self.joined
    }
}

/// The pin that `tokens` start with, and how many of them it takes.
fn joined_name(tokens: &[Token]) -> Option<(Token, usize)> {
    let [Token::Word(family), Token::Number(number), after @ ..] = tokens else {
        return None;
    };
    if !NUMBERED.contains(&family.as_str()) || number.fract() != 0.0 {
        return None;
    }
    let name = format!("{family}{number}");
    match after {
        [Token::Word(side), ..] if is_side(side) => Some((Token::Word(name + side), 3)),
        [Token::Edge(side, kind), ..] if is_side(side) => {
            Some((Token::Edge(name + side, *kind), 3))
        }
        [Token::Operator(sign), next @ ..]
            if next.first() != Some(&Token::Operator(Operator::Above)) =>
        {
            Some(with_sign(name, *sign))
        }
        _ => Some((Token::Word(name), 2)),
    }
}

/// A numbered pin and the operator after it, which is its edge or none of it.
fn with_sign(name: String, sign: Operator) -> (Token, usize) {
    match sign.to_edge_kind() {
        Some(kind) => (Token::Edge(name, kind), 3),
        None => (Token::Word(name), 2),
    }
}

fn is_side(word: &str) -> bool {
    word == "in" || word == "out"
}

#[cfg(test)]
mod tests {
    use super::super::edge::EdgeKind;
    use super::super::tokenizer::Tokenizer;
    use super::*;

    fn first(rule: &str) -> Token {
        let tokens = Tokenizer::new(rule).tokenize().expect("it reads");
        NameJoiner::new(&tokens).join().remove(0)
    }

    #[test]
    fn the_words_of_a_pin_are_one_name() {
        assert_eq!(first("GPIO 8 out high"), Token::Word("gpio8out".into()));
        assert_eq!(
            first("gpio 8 in+ -> x"),
            Token::Edge("gpio8in".into(), EdgeKind::Rise)
        );
        assert_eq!(
            first("irq 3- -> x"),
            Token::Edge("irq3".into(), EdgeKind::Fall)
        );
        assert_eq!(first("uo 2 >= 3"), Token::Word("uo2".into()));
    }

    #[test]
    fn a_number_after_another_word_stays_apart() {
        assert_eq!(first("high 8"), Token::Word("high".into()));
        assert_eq!(first("gpio 8.5"), Token::Word("gpio".into()));
    }
}
