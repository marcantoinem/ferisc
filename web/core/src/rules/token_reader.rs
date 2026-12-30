//! Reading tokens in order.

use super::token::Token;

/// Reads the tokens of a rule one after the other.
pub struct TokenReader {
    /// Position Usage: by the number of the token in the rule.
    tokens: Vec<Token>,
    position: usize,
}

impl TokenReader {
    pub fn new(tokens: Vec<Token>) -> Self {
        TokenReader {
            tokens,
            position: 0,
        }
    }

    /// The next token, which stays the next one.
    pub fn next_token(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    pub fn read(&mut self) -> Option<Token> {
        let token = self.next_token().cloned();
        self.position += 1;
        token
    }

    /// Reads the next token when it is `token`; the result says whether it
    /// was.
    pub fn read_if(&mut self, token: &Token) -> bool {
        let is_next = self.next_token() == Some(token);
        self.position += usize::from(is_next);
        is_next
    }
}
