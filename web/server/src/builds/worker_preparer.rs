//! The worker crates on the disk.

use super::config::Config;
use super::request::Request;
use super::toolchain::Toolchain;
use super::worker_crate::WorkerCrate;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::process::Command;

/// Prepares the worker crates and the dependencies they build with.
pub struct WorkerPreparer<'a> {
    config: &'a Config,
    toolchain: &'a Toolchain,
}

impl<'a> WorkerPreparer<'a> {
    pub fn new(config: &'a Config, toolchain: &'a Toolchain) -> Self {
        WorkerPreparer { config, toolchain }
    }

    /// Vendors the dependencies, which takes a network, unless a start
    /// before this one did; then lays out the workers.
    ///
    /// # Errors
    ///
    /// When cargo fails, or a file cannot be written.
    pub async fn prepare(&self) -> Result<Vec<WorkerCrate>, String> {
        if !self.vendor().join(".done").exists() {
            self.vendor_dependencies().await?;
        }
        let names = (0..self.config.worker_count).map(|index| format!("worker-{index}"));
        names
            .map(|name| self.lay_out(&name).map_err(|error| error.to_string()))
            .collect()
    }
}

impl WorkerPreparer<'_> {
    fn vendor(&self) -> PathBuf {
        self.config.data.join("vendor")
    }

    fn seed_lock(&self) -> PathBuf {
        self.config.data.join("seed/Cargo.lock")
    }

    /// The dependencies of a worker crate, at the versions of the in-page
    /// build (web/core/Cargo.lock).
    async fn vendor_dependencies(&self) -> Result<(), String> {
        let seed = self
            .written_crate("seed")
            .map_err(|error| error.to_string())?;
        // With no lock file, cargo picks the versions.
        let _ = std::fs::copy(
            self.config.repo.join("web/core/Cargo.lock"),
            self.seed_lock(),
        );
        let mut command = Command::new(self.toolchain.cargo());
        command
            .args(["vendor", "--manifest-path"])
            .arg(seed.directory().join("Cargo.toml"));
        command
            .arg(self.vendor())
            .env("RUSTC", self.toolchain.rustc())
            .stdout(Stdio::null());
        let output = command.output().await.map_err(|error| error.to_string())?;
        if !output.status.success() {
            let log = String::from_utf8_lossy(&output.stderr);
            return Err(format!("cargo vendor failed:\n{log}"));
        }
        std::fs::write(self.vendor().join(".done"), "").map_err(|error| error.to_string())
    }

    /// The crate `name` of the data directory, with the warm-up program.
    fn written_crate(&self, name: &str) -> std::io::Result<WorkerCrate> {
        let worker = WorkerCrate::new(self.config.data.join(name), &self.config.repo);
        let warm_up = Request::warm_up();
        worker.write(&warm_up.source, &warm_up.call)?;
        Ok(worker)
    }

    fn lay_out(&self, name: &str) -> std::io::Result<WorkerCrate> {
        let worker = self.written_crate(name)?;
        let directory = worker.directory();
        std::fs::create_dir_all(directory.join(".cargo"))?;
        std::fs::write(
            directory.join(".cargo/config.toml"),
            cargo_config(&self.vendor()),
        )?;
        std::fs::create_dir_all(directory.join("cargo-home"))?;
        let lock = directory.join("Cargo.lock");
        if !lock.exists() {
            // With no lock file, cargo makes one from the vendored crates.
            let _ = std::fs::copy(self.seed_lock(), lock);
        }
        Ok(worker)
    }
}

fn cargo_config(vendor: &Path) -> String {
    format!(
        "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = \"{}\"\n\n[net]\noffline = true\n",
        vendor.display()
    )
}
