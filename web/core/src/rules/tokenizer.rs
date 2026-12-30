//! The words of a rule's text.

use super::edge::EdgeKind;
use super::operator::SPELLINGS;
use super::token::Token;

/// Tokenizes one rule, in any case; spaces and commas separate.
pub struct Tokenizer {
    /// Position Usage: the text in lower case, by character.
    text: Vec<char>,
    position: usize,
    /// Arrival Usage: the tokens so far, in the order of the text.
    tokens: Vec<Token>,
}

impl Tokenizer {
    pub fn new(rule: &str) -> Self {
        let text = rule.to_lowercase().replace("+/-", "±").replace("+-", "±");
        Tokenizer {
            text: text.chars().collect(),
            position: 0,
            tokens: Vec::new(),
        }
    }

    /// # Errors
    ///
    /// When a character is no part of a rule, or a number does not read.
    pub fn tokenize(mut self) -> Result<Vec<Token>, String> {
        while let Some(&first) = self.text.get(self.position) {
            self.read_from(first)?;
        }
        Ok(self.tokens)
    }
}

impl Tokenizer {
    fn read_from(&mut self, first: char) -> Result<(), String> {
        match first {
            _ if first.is_whitespace() || first == ',' => self.position += 1,
            '0'..='9' => self.read_number()?,
            '.' if self.character(1).is_some_and(|c| c.is_ascii_digit()) => self.read_number()?,
            _ if is_letter(first) => self.read_word(),
            _ => self.read_operator(first)?,
        }
        Ok(())
    }

    /// The character `ahead_count` further than the current one.
    fn character(&self, ahead_count: usize) -> Option<char> {
        self.text.get(self.position + ahead_count).copied()
    }

    fn read_while(&mut self, belongs: fn(&Self) -> bool) -> String {
        let begin = self.position;
        while belongs(self) {
            self.position += 1;
        }
        self.text[begin..self.position].iter().collect()
    }

    fn read_word(&mut self) {
        let word = self.read_while(|this| {
            this.character(0)
                .is_some_and(|c| is_letter(c) || c.is_ascii_digit())
        });
        let token = match self.read_edge_suffix() {
            Some(kind) => Token::Edge(word, kind),
            None => Token::Word(word),
        };
        self.tokens.push(token);
    }

    /// The edge sign that ends a pin's name; a `-` that starts an arrow is
    /// none.
    fn read_edge_suffix(&mut self) -> Option<EdgeKind> {
        let kind = match (self.character(0)?, self.character(1)) {
            ('+', _) => EdgeKind::Rise,
            ('-', Some('>')) => return None,
            ('-', _) => EdgeKind::Fall,
            ('*', _) => EdgeKind::Any,
            _ => return None,
        };
        self.position += 1;
        Some(kind)
    }

    fn read_number(&mut self) -> Result<(), String> {
        let digits = self.read_while(|this| match this.character(0) {
            Some('.') => this.character(1) != Some('.'),
            Some(c) => c.is_ascii_digit(),
            None => false,
        });
        let number = digits
            .parse()
            .map_err(|_| format!("{digits} is not a number"))?;
        self.tokens.push(Token::Number(number));
        Ok(())
    }

    fn read_operator(&mut self, first: char) -> Result<(), String> {
        let ahead: String = [Some(first), self.character(1)]
            .into_iter()
            .flatten()
            .collect();
        let known = SPELLINGS
            .iter()
            .find(|(spelling, _)| ahead.starts_with(spelling));
        let (spelling, operator) = known.ok_or_else(|| format!("'{first}' is not understood"))?;
        self.position += spelling.chars().count();
        self.tokens.push(Token::Operator(*operator));
        Ok(())
    }
}

/// `µ` is a letter: the micro sign or the Greek one.
fn is_letter(c: char) -> bool {
    c.is_ascii_alphabetic() || matches!(c, '_' | 'µ' | 'μ')
}

#[cfg(test)]
mod tests {
    use super::super::operator::Operator;
    use super::*;

    #[test]
    fn an_arrow_is_not_an_edge() {
        let tokens = Tokenizer::new("CS- ->sck->x").tokenize().expect("it reads");
        assert_eq!(
            tokens,
            [
                Token::Edge("cs".into(), EdgeKind::Fall),
                Token::Operator(Operator::Arrow),
                Token::Word("sck".into()),
                Token::Operator(Operator::Arrow),
                Token::Word("x".into()),
            ]
        );
    }

    #[test]
    fn a_range_does_not_end_in_its_number() {
        let tokens = Tokenizer::new("1.5..2us").tokenize().expect("it reads");
        assert_eq!(
            tokens,
            [
                Token::Number(1.5),
                Token::Operator(Operator::Range),
                Token::Number(2.0),
                Token::Word("us".into()),
            ]
        );
    }

    #[test]
    fn what_does_not_read_is_named() {
        assert_eq!(
            Tokenizer::new("$").tokenize(),
            Err("'$' is not understood".to_string())
        );
        assert_eq!(
            Tokenizer::new("1.2.3").tokenize(),
            Err("1.2.3 is not a number".to_string())
        );
    }
}
