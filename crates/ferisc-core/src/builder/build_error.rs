//! Why a program cannot be built.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildError {
    /// One message per problem, each starting with the statement it comes from.
    pub messages: Vec<String>,
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.messages.join("\n"))
    }
}

impl std::error::Error for BuildError {}
