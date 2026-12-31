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
    /// The statement of a problem that no single one causes.
    pub const WHOLE_PROGRAM: &'static str = "program";

    pub fn new() -> Self {
        Reporter {
            statement: Self::WHOLE_PROGRAM,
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

    pub fn report_if(&mut self, is_wrong: bool, problem: impl fmt::Display) {
        if is_wrong {
            self.report(problem);
        }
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
