//! The crate a program is built in.

use std::io;
use std::path::{Path, PathBuf};

const MANIFEST_TEMPLATE: &str = include_str!("../../template/Cargo.toml");
const MAIN_TEMPLATE: &str = include_str!("../../template/main.rs");

/// A crate that builds one program and prints its answer, in a directory of
/// its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerCrate {
    directory: PathBuf,
    manifest: String,
}

impl WorkerCrate {
    /// A crate that builds against the crates of `repo`; nothing is written
    /// yet.
    pub fn new(directory: PathBuf, repo: &Path) -> Self {
        let manifest = MANIFEST_TEMPLATE.replace("@REPO@", &repo.display().to_string());
        WorkerCrate {
            directory,
            manifest,
        }
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// The program that cargo makes of the crate.
    pub fn binary(&self) -> PathBuf {
        self.directory.join("target/debug/ferisc-user")
    }

    /// Writes the crate for a source, with the call appended as
    /// `__ferisc_build`. The other files keep their time when they are
    /// already as they should.
    ///
    /// # Errors
    ///
    /// When a file cannot be written.
    pub fn write(&self, source: &str, call: &str) -> io::Result<()> {
        std::fs::create_dir_all(self.directory.join("src"))?;
        write_if_changed(&self.directory.join("Cargo.toml"), &self.manifest)?;
        write_if_changed(&self.directory.join("src/main.rs"), MAIN_TEMPLATE)?;
        let program = format!(
            "{source}\n#[doc(hidden)]\n#[allow(dead_code)]\npub fn __ferisc_build() -> ::ferisc::Program {{\n    {call}\n}}\n"
        );
        std::fs::write(self.directory.join("src/program.rs"), program)
    }
}

fn write_if_changed(path: &Path, text: &str) -> io::Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|written| written == text) {
        return Ok(());
    }
    std::fs::write(path, text)
}
