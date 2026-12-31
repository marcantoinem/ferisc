use std::io;
use std::process::{Output, Stdio};
use std::time::Duration;
use tokio::process::Command;

/// Runs commands, each in its own process group, which is killed when it
/// takes too long.
pub struct ProcessRunner {
    timeout: Duration,
    /// The address space of the process.
    memory_limit_bytes: Option<u64>,
}

impl ProcessRunner {
    pub fn new(timeout: Duration, memory_limit_bytes: Option<u64>) -> Self {
        ProcessRunner {
            timeout,
            memory_limit_bytes,
        }
    }

    /// Runs `command` to its end, whatever its status. A run that is dropped
    /// kills the process.
    ///
    /// # Errors
    ///
    /// When the command does not start, or does not end in time.
    pub async fn run(&self, mut command: Command) -> Result<Output, String> {
        command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        command.process_group(0);
        let limit = self.memory_limit_bytes;
        // SAFETY: between fork and exec the closure only calls `setrlimit`,
        // which is async-signal-safe, and allocates nothing.
        unsafe { command.pre_exec(move || limit_memory(limit)) };
        let child = command.spawn().map_err(|error| error.to_string())?;
        let group = child.id();
        match tokio::time::timeout(self.timeout, child.wait_with_output()).await {
            Ok(output) => output.map_err(|error| error.to_string()),
            Err(_) => Err(self.stop_late(group)),
        }
    }

    /// Kills a process group that took too long and gives the error to report.
    fn stop_late(&self, group: Option<u32>) -> String {
        group.into_iter().for_each(kill_group);
        format!("stopped after {} s", self.timeout.as_secs())
    }
}

/// A limit that the system refuses is left out.
fn limit_memory(bytes: Option<u64>) -> io::Result<()> {
    let Some(bytes) = bytes else {
        return Ok(());
    };
    let limit = libc::rlimit {
        rlim_cur: bytes,
        rlim_max: bytes,
    };
    // SAFETY: `limit` outlives the call, which only reads it.
    unsafe { libc::setrlimit(libc::RLIMIT_AS, &limit) };
    Ok(())
}

fn kill_group(leader: u32) {
    // SAFETY: `kill` touches no memory of this process.
    unsafe { libc::kill(-(leader as i32), libc::SIGKILL) };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    #[tokio::test]
    async fn a_command_that_ends_gives_its_output() {
        let runner = ProcessRunner::new(Duration::from_secs(10), None);
        let output = runner
            .run(shell("echo out; exit 3"))
            .await
            .expect("it ends");
        assert_eq!(
            (output.stdout.as_slice(), output.status.code()),
            (&b"out\n"[..], Some(3))
        );
    }

    #[tokio::test]
    async fn a_command_that_does_not_end_is_stopped() {
        let runner = ProcessRunner::new(Duration::ZERO, None);
        let error = runner.run(shell("sleep 60")).await.expect_err("too long");
        assert_eq!(error, "stopped after 0 s");
    }

    #[tokio::test]
    async fn the_memory_limit_holds_in_the_process() {
        let runner = ProcessRunner::new(Duration::from_secs(10), Some(1 << 30));
        let output = runner.run(shell("ulimit -v")).await.expect("it ends");
        assert_eq!(output.stdout, b"1048576\n");
    }

    #[tokio::test]
    async fn a_command_that_does_not_exist_is_an_error() {
        let runner = ProcessRunner::new(Duration::from_secs(10), None);
        assert!(runner.run(Command::new("/nowhere/ferisc")).await.is_err());
    }
}
