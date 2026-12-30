//! How the server builds.

use std::path::PathBuf;
use std::time::Duration;

/// What cargo and the built programs run in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sandbox {
    /// The rights of the server.
    None,
    Bwrap,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// The ferisc repository: the crates the programs build against.
    pub repo: PathBuf,
    /// Worker crates and vendored dependencies; an absolute path.
    pub data: PathBuf,
    /// Builds at the same time.
    pub worker_count: usize,
    pub sandbox: Sandbox,
    pub build_timeout: Duration,
    pub run_timeout: Duration,
}

impl Sandbox {
    /// Its name in the API.
    pub fn as_name(self) -> &'static str {
        match self {
            Sandbox::None => "none",
            Sandbox::Bwrap => "bwrap",
        }
    }
}
