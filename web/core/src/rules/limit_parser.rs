//! The limit that ends a rule.

use super::limit::{Bound, Limit};
use super::operator::Operator;
use super::quantity::{Quantity, QuantityKind};
use super::token::Token;
use super::token_reader::TokenReader;

/// What `=` alone allows on both sides.
const DEFAULT_TOLERANCE_CYCLES: f64 = 0.5;

/// Parses what follows the measure of a rule, to its end.
pub struct LimitParser<'a> {
    reader: &'a mut TokenReader,
    kind: QuantityKind,
}

impl<'a> LimitParser<'a> {
    pub fn new(reader: &'a mut TokenReader, kind: QuantityKind) -> Self {
        LimitParser { reader, kind }
    }

    /// # Errors
    ///
    /// When there is no limit, it does not read, or something follows it.
    pub fn parse(mut self) -> Result<Limit, String> {
        let limit = match self.reader.next_token().cloned() {
            Some(Token::Operator(
                operator @ (Operator::AtLeast
                | Operator::AtMost
                | Operator::Above
                | Operator::Below
                | Operator::Equal),
            )) => self.parse_comparison(operator)?,
            Some(Token::Word(word)) if word == "in" || word == "between" => {
                self.parse_named_range()?
            }
            Some(Token::Number(_)) => self.parse_range()?,
            Some(other) => return Err(format!("a limit should follow, not {other}")),
            None => {
                return Err("a limit is missing: >= 4us, <= 1ms, = 1.6us ± 2%, 1us..2us".into());
            }
        };
        match self.reader.read() {
            Some(token) => Err(format!("{token} is left over")),
            None => Ok(limit),
        }
    }
}

impl LimitParser<'_> {
    fn parse_comparison(&mut self, operator: Operator) -> Result<Limit, String> {
        self.reader.read();
        let quantity = self.parse_quantity()?;
        // A rate of f or more is a period of 1/f or less.
        let to_bound = |is_strict| {
            Some(Bound {
                amount: quantity.amount,
                is_strict,
            })
        };
        match (operator, quantity.is_rate) {
            (Operator::AtLeast, false) | (Operator::AtMost, true) => Ok(Limit {
                min: to_bound(false),
                max: None,
            }),
            (Operator::Above, false) | (Operator::Below, true) => Ok(Limit {
                min: to_bound(true),
                max: None,
            }),
            (Operator::AtMost, false) | (Operator::AtLeast, true) => Ok(Limit {
                min: None,
                max: to_bound(false),
            }),
            (Operator::Below, false) | (Operator::Above, true) => Ok(Limit {
                min: None,
                max: to_bound(true),
            }),
            _ => self.parse_tolerance(quantity.amount),
        }
    }

    /// What follows an exact amount: `± 2%`, `± 150ns` or nothing.
    fn parse_tolerance(&mut self, amount: f64) -> Result<Limit, String> {
        let tolerance = match self.reader.read_if(&Token::Operator(Operator::PlusMinus)) {
            true => self.parse_given_tolerance(amount)?,
            false => self.default_tolerance(),
        };
        Ok(Limit {
            min: Some(Bound::inclusive(amount - tolerance)),
            max: Some(Bound::inclusive(amount + tolerance)),
        })
    }

    fn parse_given_tolerance(&mut self, amount: f64) -> Result<f64, String> {
        let Some(Token::Number(number)) = self.reader.read() else {
            return Err("a tolerance is missing after ±".into());
        };
        if self.reader.read_if(&Token::Operator(Operator::Percent)) {
            return Ok(amount * number / 100.0);
        }
        self.with_unit(number).map(|quantity| quantity.amount)
    }

    fn default_tolerance(&self) -> f64 {
        match self.kind {
            QuantityKind::Count => 0.0,
            QuantityKind::Time => DEFAULT_TOLERANCE_CYCLES,
        }
    }

    fn parse_named_range(&mut self) -> Result<Limit, String> {
        self.reader.read();
        self.parse_range()
    }

    fn parse_range(&mut self) -> Result<Limit, String> {
        let from = self.parse_quantity()?;
        match self.reader.read() {
            Some(Token::Operator(Operator::Range | Operator::Minus)) => {}
            Some(Token::Word(word)) if word == "and" || word == "to" => {}
            _ => return Err("a range is two times: 1us..2us".into()),
        }
        let to = self.parse_quantity()?;
        Ok(Limit::between(from.amount, to.amount))
    }

    fn parse_quantity(&mut self) -> Result<Quantity, String> {
        match self.reader.read() {
            Some(Token::Number(number)) => self.with_unit(number),
            _ => Err("a time is missing".into()),
        }
    }

    /// `number` in the unit that follows, if any; a count has none.
    fn with_unit(&mut self, number: f64) -> Result<Quantity, String> {
        let unit = match (self.kind, self.reader.next_token().cloned()) {
            (QuantityKind::Time, Some(Token::Word(unit))) => unit,
            _ => return Ok(Quantity::plain(number)),
        };
        self.reader.read();
        Quantity::from_unit(number, &unit)
            .ok_or_else(|| format!("'{unit}' is not a unit (cycles, ns, us, ms, Hz, kHz, MHz)"))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tokenizer::Tokenizer;
    use super::*;

    fn parse(text: &str, kind: QuantityKind) -> Result<Limit, String> {
        let mut reader = TokenReader::new(Tokenizer::new(text).tokenize()?);
        LimitParser::new(&mut reader, kind).parse()
    }

    fn at_least(amount: f64, is_strict: bool) -> Limit {
        Limit {
            min: Some(Bound { amount, is_strict }),
            max: None,
        }
    }

    #[test]
    fn a_comparison_bounds_one_side() {
        assert_eq!(
            parse(">= 4us", QuantityKind::Time),
            Ok(at_least(240.0, false))
        );
        assert_eq!(parse("> 10", QuantityKind::Time), Ok(at_least(10.0, true)));
    }

    #[test]
    fn a_rate_turns_the_comparison_round() {
        assert_eq!(
            parse("<= 100 kHz", QuantityKind::Time),
            Ok(at_least(600.0, false))
        );
        assert_eq!(
            parse("< 1 MHz", QuantityKind::Time),
            Ok(at_least(60.0, true))
        );
    }

    #[test]
    fn an_exact_amount_has_a_tolerance() {
        let cases = [
            ("= 100 ± 2%", Limit::between(98.0, 102.0)),
            ("= 100 +- 100ns", Limit::between(94.0, 106.0)),
            ("= 100", Limit::between(99.5, 100.5)),
        ];
        for (text, limit) in cases {
            assert_eq!(parse(text, QuantityKind::Time), Ok(limit), "{text}");
        }
        assert_eq!(
            parse("= 16", QuantityKind::Count),
            Ok(Limit::between(16.0, 16.0))
        );
    }

    #[test]
    fn a_range_is_two_amounts_in_any_order() {
        for text in [
            "100ns..1us",
            "in 1us..100ns",
            "between 100ns and 1us",
            "100ns to 1us",
            "6 - 60",
        ] {
            assert_eq!(
                parse(text, QuantityKind::Time),
                Ok(Limit::between(6.0, 60.0)),
                "{text}"
            );
        }
    }

    #[test]
    fn what_does_not_read_is_said() {
        let cases = [
            ("", "a limit is missing"),
            ("high", "a limit should follow, not 'high'"),
            (">=", "a time is missing"),
            (">= 3 parsecs", "'parsecs' is not a unit"),
            ("= 3 ±", "a tolerance is missing"),
            ("3 4", "a range is two times"),
            (">= 3 us 4", "4 is left over"),
        ];
        for (text, says) in cases {
            let error = parse(text, QuantityKind::Time).expect_err(text);
            assert!(error.contains(says), "{text}: {error}");
        }
    }
}
