//! Builds the Rust programs of the page with cargo: each request writes the
//! page's source into a small crate (template/), builds it with rustc, runs
//! it, and answers what the program printed: the same JSON as the in-page
//! frontend (`ferisc_web::BuildAnswer`), or rustc's errors by line.
//!
//! A pool of worker crates keeps their target directories, so after the
//! first build only the page's crate compiles (about a second). Builds are
//! offline, on crates vendored once at setup. Both steps run in a
//! bubblewrap sandbox when there is one: read-only system, no home
//! directories, no network, only the worker's directory writable; and
//! under time and memory limits.

mod cargo_error_reader;
mod command_builder;
mod config;
mod failure;
mod log_tail;
mod panic_reader;
mod process_runner;
mod program_builder;
mod request;
mod toolchain;
mod worker_crate;
mod worker_pool;
mod worker_preparer;

pub use config::{Config, Sandbox};
pub use failure::Failure;
pub use program_builder::ProgramBuilder;
pub use request::Request;
