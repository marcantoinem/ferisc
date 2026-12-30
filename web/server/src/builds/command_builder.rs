//! Commands in the sandbox.

use super::config::{Config, Sandbox};
use super::toolchain::Toolchain;
use super::worker_crate::WorkerCrate;
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

/// Every home directory is hidden.
const HOME_DIRECTORIES: [&str; 2] = ["/home", "/root"];

/// What a command may do to its worker's directory, in the sandbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
}

/// Builds the commands that run in a worker's directory, in the sandbox when
/// there is one, with nothing of the server's environment.
pub struct CommandBuilder<'a> {
    config: &'a Config,
    toolchain: &'a Toolchain,
}

impl<'a> CommandBuilder<'a> {
    pub fn new(config: &'a Config, toolchain: &'a Toolchain) -> Self {
        CommandBuilder { config, toolchain }
    }

    /// cargo, to build the worker's crate.
    pub fn build_cargo(&self, worker: &WorkerCrate) -> Command {
        let mut command = self.build(worker, Access::Write, &self.toolchain.cargo());
        command.args([
            "build",
            "--offline",
            "--quiet",
            "--message-format=json-diagnostic-rendered-ansi",
        ]);
        command
    }

    /// The program that cargo made, which writes nothing.
    pub fn build_program(&self, worker: &WorkerCrate) -> Command {
        self.build(worker, Access::Read, &worker.binary())
    }
}

impl CommandBuilder<'_> {
    fn build(&self, worker: &WorkerCrate, access: Access, program: &Path) -> Command {
        let environment = self.environment(worker);
        let mut command = match self.config.sandbox {
            Sandbox::None => bare_command(program),
            Sandbox::Bwrap => self.bwrap_command(worker, access, program, &environment),
        };
        command
            .current_dir(worker.directory())
            .envs(environment)
            .stdin(Stdio::null());
        command
    }

    fn environment(&self, worker: &WorkerCrate) -> [(&'static str, String); 6] {
        let bin = self.toolchain.bin();
        let own_path = std::env::var("PATH").unwrap_or_default();
        let path = format!("{}:/usr/local/bin:/usr/bin:/bin:{own_path}", bin.display());
        [
            ("PATH", path),
            ("HOME", text(worker.directory())),
            ("CARGO_HOME", text(&worker.directory().join("cargo-home"))),
            ("RUSTC", text(&self.toolchain.rustc())),
            ("CARGO_TERM_COLOR", "never".to_string()),
            ("RUST_BACKTRACE", "0".to_string()),
        ]
    }

    fn bwrap_command(
        &self,
        worker: &WorkerCrate,
        access: Access,
        program: &Path,
        environment: &[(&'static str, String)],
    ) -> Command {
        let mut command = Command::new("bwrap");
        command.args([
            "--ro-bind",
            "/",
            "/",
            "--dev",
            "/dev",
            "--proc",
            "/proc",
            "--tmpfs",
            "/tmp",
        ]);
        let homes = HOME_DIRECTORIES
            .into_iter()
            .filter(|home| Path::new(home).exists());
        homes.for_each(|home| hide(&mut command, home));
        // Then show back what builds need: the toolchain, the repository (the
        // crates and the docs they include), but not the other workers'
        // sources.
        show(&mut command, Access::Read, self.toolchain.sysroot());
        show(&mut command, Access::Read, &self.config.repo);
        hide(&mut command, &text(&self.config.data));
        show(&mut command, Access::Read, &self.config.data.join("vendor"));
        show(&mut command, access, worker.directory());
        command.arg("--chdir").arg(worker.directory());
        command.args([
            "--unshare-all",
            "--die-with-parent",
            "--new-session",
            "--clearenv",
        ]);
        for (name, value) in environment {
            command.args(["--setenv", name, value]);
        }
        command.arg("--").arg(program);
        command
    }
}

fn bare_command(program: &Path) -> Command {
    let mut command = Command::new(program);
    command.env_clear();
    command
}

/// Puts an empty directory over this one.
fn hide(command: &mut Command, directory: &str) {
    command.args(["--tmpfs", directory]);
}

/// Shows a directory at its own path.
fn show(command: &mut Command, access: Access, directory: &Path) {
    let option = match access {
        Access::Read => "--ro-bind",
        Access::Write => "--bind",
    };
    command.arg(option).args([directory, directory]);
}

fn text(path: &Path) -> String {
    path.display().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    async fn arguments(access: Access) -> String {
        let toolchain = Toolchain::find().await.expect("a toolchain");
        let config = Config {
            repo: "/repo".into(),
            data: "/data".into(),
            worker_count: 1,
            sandbox: Sandbox::Bwrap,
            build_timeout: Duration::ZERO,
            run_timeout: Duration::ZERO,
        };
        let worker = WorkerCrate::new("/data/worker-0".into(), &config.repo);
        let builder = CommandBuilder::new(&config, &toolchain);
        let command = builder.build(&worker, access, Path::new("/program"));
        let arguments: Vec<_> = command
            .as_std()
            .get_args()
            .map(|a| a.to_string_lossy())
            .collect();
        arguments.join(" ")
    }

    #[tokio::test]
    async fn the_sandbox_hides_the_other_workers() {
        let arguments = arguments(Access::Read).await;
        let data = "--tmpfs /data --ro-bind /data/vendor /data/vendor \
                    --ro-bind /data/worker-0 /data/worker-0 --chdir /data/worker-0";
        assert!(arguments.contains(data), "{arguments}");
        assert!(arguments.ends_with("-- /program"), "{arguments}");
    }

    #[tokio::test]
    async fn only_a_build_writes_its_directory() {
        let bind = " --bind /data/worker-0 /data/worker-0 ";
        assert!(arguments(Access::Write).await.contains(bind));
        assert!(!arguments(Access::Read).await.contains(" --bind "));
    }
}
