//! What makes an example.

use super::example::Example;

/// Builds one example of the page.
pub trait ExampleBuilder {
    /// The example, whole: its programs, its board and its test bench.
    fn build(&self) -> Example;
}
