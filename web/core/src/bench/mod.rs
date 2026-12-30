//! The test bench: one run of a setup, from reset, with its stimulus and
//! what it should give. This is what the page reruns each time the program
//! changes, so a protocol is checked while it is written.
//!
//! Besides what [`BoardLoader::load`](crate::board::BoardLoader::load)
//! takes, the setup has:
//! - `run`: cycles to run after enabling;
//! - `device` and `device_auto`: a board device that sends when the run
//!   starts, or one that answers, on the board for the whole run;
//! - `decoders`: decoder setups;
//! - `checks`: what to expect, each `{kind, expect, ..}` with `expect` as
//!   words (`0x41 66 'hi'`):
//!   - `frames`: the values decoder number `decoder` reads on its lines;
//!   - `rx`: the words in RX FIFO `sm` after the run (`field`: `word`, or
//!     `top`/`low` for one byte of each word). Reading empties the FIFO.
//!   - `wave`: the levels of trace row `row` from the start of the run,
//!     as `level cycles, ..` (what the Levels device plays): a reference
//!     waveform, for a protocol no decoder knows. It answers `at`, the
//!     cycle of the first difference.
//!   - `memory`: the memory of the board device after the run, for a
//!     device that answers, from address 0.
//!   - `contract`: the timing contract of state machine `sm`'s program,
//!     checked without running it on every path through the code, as the
//!     loader's `certify` does. It answers `path`, the addresses where the
//!     program first breaks it.
//!   - `timing`: rules on the times between edges, as a datasheet gives
//!     them, on pin `row` when a rule names none. It answers `rules`, what
//!     each found, and `at`/`span`, the first interval out.

mod bench_runner;
mod check_runner;
mod value_reading;
mod wave_checker;

pub use bench_runner::BenchRunner;
