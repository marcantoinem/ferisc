//! The build of a request.

use super::cargo_error_reader::CargoErrorReader;
use super::command_builder::CommandBuilder;
use super::config::Config;
use super::failure::Failure;
use super::log_tail::LogTail;
use super::panic_reader::PanicReader;
use super::process_runner::ProcessRunner;
use super::request::Request;
use super::toolchain::Toolchain;
use super::worker_crate::WorkerCrate;
use super::worker_pool::WorkerPool;
use super::worker_preparer::WorkerPreparer;
use serde_json::{Value, json};
use std::process::Output;
use std::time::{Duration, Instant};

/// The longest call.
const MAX_CALL_BYTES: usize = 400;

/// How long a request waits for a free worker.
const QUEUE_TIMEOUT: Duration = Duration::from_secs(30);

/// How long the dependencies of a worker take at most.
const WARM_UP_TIMEOUT: Duration = Duration::from_secs(900);

/// The address space of a program that builds itself.
const PROGRAM_MEMORY_BYTES: u64 = 1 << 30;

/// Lines of cargo's log, when it says no error of rustc.
const LOG_LINE_COUNT: usize = 40;

/// Builds the page's programs with the real cargo.
pub struct ProgramBuilder {
    config: Config,
    toolchain: Toolchain,
    pool: WorkerPool,
}

impl ProgramBuilder {
    /// Finds the toolchain, vendors the dependencies (once, with a network)
    /// and lays out the worker crates.
    ///
    /// # Errors
    ///
    /// When there is no toolchain, or the workers cannot be prepared.
    pub async fn new(config: Config) -> Result<Self, String> {
        let toolchain = Toolchain::find().await?;
        let workers = WorkerPreparer::new(&config, &toolchain).prepare().await?;
        Ok(ProgramBuilder {
            config,
            toolchain,
            pool: WorkerPool::new(workers),
        })
    }

    /// What `rustc --version` prints.
    pub fn version(&self) -> &str {
        self.toolchain.version()
    }

    /// Builds the warm-up program in every worker, so their dependencies are
    /// compiled before the first request.
    ///
    /// # Errors
    ///
    /// When it does not build in one of them.
    pub async fn warm(&self) -> Result<(), String> {
        for worker in self.pool.free_workers() {
            let start = Instant::now();
            let answer = self
                .build_in(&worker, &Request::warm_up(), WARM_UP_TIMEOUT)
                .await;
            let answer = answer.unwrap_or_else(|failure| failure.to_value());
            let directory = worker.directory().display();
            if answer["ok"] != true {
                return Err(format!("warm-up build failed in {directory}: {answer}"));
            }
            eprintln!(
                "ferisc-web-server: {directory} ready in {:.0?}",
                start.elapsed()
            );
        }
        Ok(())
    }

    /// Builds a request in a free worker. The answer is what the program
    /// printed with `cargo` and `build_ms`, or `{ok: false, errors}`.
    pub async fn build(&self, request: &Request) -> Value {
        let answer = self.build_in_pool(request).await;
        answer.unwrap_or_else(|failure| failure.to_value())
    }
}

impl ProgramBuilder {
    async fn build_in_pool(&self, request: &Request) -> Result<Value, Failure> {
        if request.source.len() > Request::MAX_SOURCE_BYTES {
            let limit = Request::MAX_SOURCE_BYTES / 1024;
            return Err(Failure::from_message(format!(
                "the source is over {limit} KiB"
            )));
        }
        let call = request.call.trim();
        if call.is_empty() || call.len() > MAX_CALL_BYTES || call.contains(['\n', '\r']) {
            return Err(Failure::from_message("the call to build, one line: tx(8)"));
        }
        let Ok(worker) = tokio::time::timeout(QUEUE_TIMEOUT, self.pool.lend()).await else {
            return Err(Failure::from_message("the build server is busy: try again"));
        };
        self.build_in(&worker, request, self.config.build_timeout)
            .await
    }

    /// rustc's errors are an answer like a program; a failure is anything
    /// else that goes wrong.
    async fn build_in(
        &self,
        worker: &WorkerCrate,
        request: &Request,
        timeout: Duration,
    ) -> Result<Value, Failure> {
        let call = request.call.trim();
        let written = worker.write(&request.source, call);
        written.map_err(|error| Failure::from_message(format!("server: {error}")))?;
        let start = Instant::now();
        let output = self.run_cargo(worker, timeout).await?;
        let build_time = start.elapsed();
        let line_count = request.source.lines().count();
        if !output.status.success() {
            return cargo_errors(&output, &CargoErrorReader::new(line_count, call));
        }
        let output = self.run_program(worker, request).await?;
        if !output.status.success() {
            let log = String::from_utf8_lossy(&output.stderr);
            return Err(PanicReader::new(line_count).read(&log));
        }
        program_answer(&output, build_time)
    }

    async fn run_cargo(&self, worker: &WorkerCrate, timeout: Duration) -> Result<Output, Failure> {
        let command = CommandBuilder::new(&self.config, &self.toolchain).build_cargo(worker);
        let output = ProcessRunner::new(timeout, None).run(command).await;
        output.map_err(|error| Failure::from_message(format!("build: {error}")))
    }

    /// The program builds itself and prints the answer.
    async fn run_program(
        &self,
        worker: &WorkerCrate,
        request: &Request,
    ) -> Result<Output, Failure> {
        let builder = CommandBuilder::new(&self.config, &self.toolchain);
        let mut command = builder.build_program(worker);
        command.args(request.to_arguments());
        let runner = ProcessRunner::new(self.config.run_timeout, Some(PROGRAM_MEMORY_BYTES));
        runner.run(command).await.map_err(|error| {
            Failure::from_message(format!(
                "the program did not finish building: {error} (an endless loop?)"
            ))
        })
    }
}

/// What rustc says of a build that failed; cargo's log when it says nothing.
fn cargo_errors(output: &Output, reader: &CargoErrorReader) -> Result<Value, Failure> {
    let errors = reader.read(&String::from_utf8_lossy(&output.stdout));
    if errors.is_empty() {
        let log = String::from_utf8_lossy(&output.stderr);
        let tail = LogTail::from_text(&log).to_lines(LOG_LINE_COUNT);
        return Err(Failure::from_message(format!("cargo failed:\n{tail}")));
    }
    Ok(json!({ "ok": false, "errors": errors, "cargo": true }))
}

fn program_answer(output: &Output, build_time: Duration) -> Result<Value, Failure> {
    let mut answer: Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| Failure::from_message(format!("server: unreadable answer: {error}")))?;
    answer["cargo"] = json!(true);
    answer["build_ms"] = json!(build_time.as_millis() as u64);
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::super::config::Sandbox;
    use super::*;

    /// A builder with no worker crate on the disk: it refuses before it
    /// builds.
    async fn refusal(source: &str, call: &str) -> Value {
        let config = Config {
            repo: "/nowhere".into(),
            data: "/nowhere".into(),
            worker_count: 0,
            sandbox: Sandbox::None,
            build_timeout: Duration::ZERO,
            run_timeout: Duration::ZERO,
        };
        let toolchain = Toolchain::find().await.expect("a toolchain");
        let builder = ProgramBuilder {
            config,
            toolchain,
            pool: WorkerPool::new(Vec::new()),
        };
        let request = Request {
            source: source.to_string(),
            call: call.to_string(),
            ..Request::warm_up()
        };
        builder.build(&request).await["errors"][0]["message"].clone()
    }

    #[tokio::test]
    async fn a_source_too_long_is_refused() {
        let source = " ".repeat(Request::MAX_SOURCE_BYTES + 1);
        assert_eq!(
            refusal(&source, "tx(8)").await,
            "the source is over 256 KiB"
        );
    }

    #[tokio::test]
    async fn a_call_is_one_short_line() {
        for call in ["", " ", "tx(8)\ntx(9)", &"x".repeat(MAX_CALL_BYTES + 1)] {
            assert_eq!(
                refusal("", call).await,
                "the call to build, one line: tx(8)"
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_request_does_not_wait_for_ever() {
        assert_eq!(
            refusal("", "tx(8)").await,
            "the build server is busy: try again"
        );
    }
}
