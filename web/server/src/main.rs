//! ferisc-web-server: the simulator page (web/dist) and a build service
//! that compiles the page's Rust programs with the real cargo and rustc.
//!
//!   cargo run --release -- [--listen 127.0.0.1:8080] [--dist DIR]
//!       [--data DIR] [--repo DIR] [--workers 2] [--sandbox auto|bwrap|none]
//!
//! The chip still runs in the browser: the server only builds programs.
//! GET /api/info says whether it can (the page falls back to its own
//! frontend when it cannot); POST /api/build takes {source, call, clkdiv,
//! pins} and answers like the in-page build. See web/README.md.

mod builds;
mod cli;
mod http;

use builds::{Config, Sandbox};
use cli::{Options, SandboxSelector};
use http::Server;
use std::process::ExitCode;

const USAGE: &str = "\
usage: ferisc-web-server [--listen ADDR:PORT] [--dist DIR] [--data DIR] [--repo DIR] \
[--workers N] [--sandbox auto|bwrap|none] [--build-timeout S] [--run-timeout S]";

/// What a command line that does not read exits with.
const USAGE_EXIT_CODE: u8 = 2;

#[tokio::main]
async fn main() -> ExitCode {
    let Some(options) = Options::from_arguments(std::env::args().skip(1)) else {
        eprintln!("{USAGE}");
        return ExitCode::from(USAGE_EXIT_CODE);
    };
    let served = match SandboxSelector::new(options.sandbox).select() {
        Ok(sandbox) => serve(options, sandbox).await,
        Err(error) => Err(error),
    };
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => fail(&error),
    }
}

fn fail(error: &str) -> ExitCode {
    eprintln!("ferisc-web-server: {error}");
    ExitCode::FAILURE
}

/// Serves until the process is stopped.
async fn serve(options: Options, sandbox: Sandbox) -> Result<(), String> {
    std::fs::create_dir_all(&options.data).expect("data directory");
    let config = Config {
        repo: options.repo,
        data: options
            .data
            .canonicalize()
            .expect("the data directory was just made"),
        worker_count: options.worker_count,
        sandbox,
        build_timeout: options.build_timeout,
        run_timeout: options.run_timeout,
    };
    Server::new(config, options.dist)
        .serve(&options.listen)
        .await
}
