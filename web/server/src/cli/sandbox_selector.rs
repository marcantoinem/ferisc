//! The sandbox of this machine.

use super::sandbox_choice::SandboxChoice;
use crate::builds::Sandbox;
use std::process::Command;

/// Selects the sandbox that builds and programs run in.
pub struct SandboxSelector {
    choice: SandboxChoice,
}

impl SandboxSelector {
    pub fn new(choice: SandboxChoice) -> Self {
        SandboxSelector { choice }
    }

    /// Warns on the standard error stream when `auto` finds no sandbox.
    ///
    /// # Errors
    ///
    /// When bubblewrap was asked for and does not work here.
    pub fn select(&self) -> Result<Sandbox, String> {
        match (self.choice, works_here()) {
            (SandboxChoice::None, _) => Ok(Sandbox::None),
            (SandboxChoice::Auto | SandboxChoice::Bwrap, true) => Ok(Sandbox::Bwrap),
            (SandboxChoice::Bwrap, false) => {
                Err("bwrap (bubblewrap) does not work here".to_string())
            }
            (SandboxChoice::Auto, false) => {
                eprintln!(
                    "ferisc-web-server: WARNING no bubblewrap sandbox: programs build and run as \
                     this user. Keep the server private, or install bubblewrap."
                );
                Ok(Sandbox::None)
            }
        }
    }
}

/// bubblewrap is installed, and may make its namespaces.
fn works_here() -> bool {
    let arguments = [
        "--ro-bind",
        "/",
        "/",
        "--unshare-all",
        "--die-with-parent",
        "true",
    ];
    let status = Command::new("bwrap").args(arguments).status();
    status.is_ok_and(|status| status.success())
}
