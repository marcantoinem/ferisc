//! The problems of a program under construction.

use super::BuildError;
use std::fmt;

/// Collects problems, each with the source statement it comes from.
#[derive(Debug)]
pub struct Reporter {
    statement: &'static str,
    /// Arrival Usage: read in the order the problems were found.
    messages: Vec<String>,
}

impl Reporter {
    pub fn new() -> Self {
        Reporter {
            statement: "program",
            messages: Vec::new(),
        }
    }

    /// The statement that [`report`](Self::report) names from now on.
    pub fn enter(&mut self, statement: &'static str) {
        self.statement = statement;
    }

    pub fn statement(&self) -> &'static str {
        self.statement
    }

    pub fn report(&mut self, problem: impl fmt::Display) {
        self.report_at(self.statement, problem);
    }

    pub fn report_at(&mut self, statement: &str, problem: impl fmt::Display) {
        self.messages.push(format!("`{statement}`: {problem}"));
    }

    /// An error with every problem reported, when there is one.
    pub fn into_result(self) -> Result<(), BuildError> {
        if self.messages.is_empty() {
            return Ok(());
        }
        Err(BuildError {
            messages: self.messages,
        })
    }
}
