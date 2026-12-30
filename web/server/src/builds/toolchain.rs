//! The Rust toolchain.

use std::path::{Path, PathBuf};
use tokio::process::Command;

/// The toolchain that `rustc` runs from, found once: later changes of the
/// `PATH`, or of rustup's default, do not change it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toolchain {
    sysroot: PathBuf,
    version: String,
}

impl Toolchain {
    /// # Errors
    ///
    /// When there is no rustc, or no cargo beside it.
    pub async fn find() -> Result<Self, String> {
        let output = Command::new("rustc")
            .args(["--print", "sysroot"])
            .output()
            .await;
        let output = output.map_err(|error| format!("rustc not found: {error}"))?;
        let sysroot = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
        let output = Command::new(sysroot.join("bin/rustc"))
            .arg("--version")
            .output()
            .await;
        let output = output.map_err(|error| format!("rustc: {error}"))?;
        let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let toolchain = Toolchain { sysroot, version };
        if !toolchain.cargo().exists() {
            return Err(format!("no cargo in {}", toolchain.sysroot.display()));
        }
        Ok(toolchain)
    }

    pub fn sysroot(&self) -> &Path {
        &self.sysroot
    }

    /// What `rustc --version` prints.
    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn bin(&self) -> PathBuf {
        self.sysroot.join("bin")
    }

    pub fn cargo(&self) -> PathBuf {
        self.sysroot.join("bin/cargo")
    }

    pub fn rustc(&self) -> PathBuf {
        self.sysroot.join("bin/rustc")
    }
}
