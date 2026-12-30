//! Timing rules: what a datasheet says of a protocol's timing, checked on
//! every occurrence in a run. One rule a line (or `;` between rules):
//!
//! ```text
//! high >= 4us                     every high pulse of the check's pin
//! t_low: scl low >= 4.7us         a name, then any pin
//! gpio8 period = 1.6us ± 2%       rise to the next rise
//! cs- -> sck+ >= 100ns            from each falling CS to the next SCK rise
//! sck- -> cs+ 50ns..1us           a range
//! gpio9 edges = 16                how many edges (rises, falls) in the run
//! break: longest low >= 88us      only the longest (or shortest) one
//! period <= 100 kHz               a frequency for a time
//! ```
//!
//! A pulse or an interval counts only when both its edges are in the run.
//! Times are cycles of the 60 MHz clock when they have no unit; `=` alone
//! allows half a cycle. Pins: `gpio8` (or `GPIO 8 out`, `out8`, `uo0`) is
//! what the chip drives, `in8` (`GPIO 8 in`, `ui3`) what it reads, `sck`,
//! `cs`, `mosi`, `miso` the host's lines, `irq0`..`irq7` the flags. A rule
//! with no pin is about the check's own pin.

mod duration;
mod edge;
mod limit;
mod limit_parser;
mod name_joiner;
mod operator;
mod quantity;
mod rule;
mod rule_checker;
mod rule_evaluator;
mod rule_parser;
mod rule_proposer;
mod token;
mod token_reader;
mod tokenizer;
mod verdict;

pub use duration::Duration;
pub use rule_checker::RuleChecker;
