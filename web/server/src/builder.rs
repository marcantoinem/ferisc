//! Builds the Rust programs of the page with cargo: each request writes the
//! page's source into a small crate (template/), builds it with rustc, runs
//! it, and answers what the program printed: the same JSON as the in-page
//! frontend (`ferisc_web::built`), or rustc's errors by line.
//!
//! A pool of worker crates keeps their target directories, so after the
//! first build only the page's crate compiles (about a second). Builds are
//! offline, on crates vendored once at setup. Both steps run in a
//! bubblewrap sandbox when there is one: read-only system, no home
//! directories, no network, only the worker's directory writable; and
//! under time and memory limits.

use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tokio::process::Command;
use tokio::sync::Semaphore;

const TEMPLATE_CARGO: &str = include_str!("../template/Cargo.toml");
const TEMPLATE_MAIN: &str = include_str!("../template/main.rs");
const WARM_SOURCE: &str = "use ferisc::prelude::*;\n#[program(set_count = 1)]\nfn warm() {\n    loop {\n        set(pins, 1);\n    }\n}\n";

pub const MAX_SOURCE: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sandbox {
    None,
    Bwrap,
}

#[derive(Debug, Clone)]
pub struct Config {
    /// The ferisc repository: the crates the programs build against.
    pub repo: PathBuf,
    /// Worker crates and vendored dependencies.
    pub data: PathBuf,
    pub workers: usize,
    pub sandbox: Sandbox,
    pub build_timeout: Duration,
    pub run_timeout: Duration,
}

#[derive(Debug, Deserialize)]
pub struct Request {
    pub source: String,
    pub call: String,
    #[serde(default)]
    pub clkdiv: u16,
    #[serde(default)]
    pub pins: Pins,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Pins {
    pub out_base: u8,
    pub set_base: u8,
    pub side_base: u8,
    pub in_base: u8,
    pub jmp_pin: u8,
}

struct Toolchain {
    sysroot: PathBuf,
    version: String,
}

pub struct Builder {
    config: Config,
    toolchain: Toolchain,
    free: Mutex<Vec<PathBuf>>,
    slots: Semaphore,
}

/// An answer with one error, at `line` (0: not a line of the source).
pub fn failure(line: usize, column: usize, message: impl Into<String>) -> Value {
    json!({ "ok": false, "errors": [{ "line": line, "column": column, "message": message.into() }] })
}

impl Builder {
    /// Finds the toolchain, vendors the dependencies (once, with network)
    /// and lays out the worker crates.
    pub async fn new(config: Config) -> Result<Builder, String> {
        let out = Command::new("rustc").args(["--print", "sysroot"]).output().await;
        let out = out.map_err(|e| format!("rustc not found: {e}"))?;
        let sysroot = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
        let version = Command::new(sysroot.join("bin/rustc")).arg("--version").output().await;
        let version = version.map_err(|e| format!("rustc: {e}"))?;
        let toolchain = Toolchain {
            version: String::from_utf8_lossy(&version.stdout).trim().to_string(),
            sysroot,
        };
        if !toolchain.sysroot.join("bin/cargo").exists() {
            return Err(format!("no cargo in {}", toolchain.sysroot.display()));
        }
        let builder = Builder {
            slots: Semaphore::new(config.workers),
            free: Mutex::new(Vec::new()),
            toolchain,
            config,
        };
        builder.setup().await?;
        Ok(builder)
    }

    pub fn version(&self) -> &str {
        &self.toolchain.version
    }

    fn cargo_toml(&self) -> String {
        TEMPLATE_CARGO.replace("@REPO@", &self.config.repo.display().to_string())
    }

    async fn setup(&self) -> Result<(), String> {
        let data = &self.config.data;
        let vendor = data.join("vendor");
        let seed = data.join("seed");
        if !vendor.join(".done").exists() {
            // The dependencies of a worker crate, at the versions of the
            // in-page build (web/core/Cargo.lock), fetched once.
            write_crate(&seed, &self.cargo_toml(), WARM_SOURCE, "warm()").map_err(|e| e.to_string())?;
            let lock = self.config.repo.join("web/core/Cargo.lock");
            let _ = std::fs::copy(&lock, seed.join("Cargo.lock"));
            let out = Command::new(self.toolchain.sysroot.join("bin/cargo"))
                .arg("vendor")
                .arg("--manifest-path")
                .arg(seed.join("Cargo.toml"))
                .arg(&vendor)
                .env("RUSTC", self.toolchain.sysroot.join("bin/rustc"))
                .stdout(Stdio::null())
                .output()
                .await
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err(format!("cargo vendor failed:\n{}", String::from_utf8_lossy(&out.stderr)));
            }
            std::fs::write(vendor.join(".done"), "").map_err(|e| e.to_string())?;
        }
        let config = format!(
            "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = \"{}\"\n\n[net]\noffline = true\n",
            vendor.display()
        );
        let mut free = Vec::new();
        for n in 0..self.config.workers {
            let dir = data.join(format!("worker-{n}"));
            write_crate(&dir, &self.cargo_toml(), WARM_SOURCE, "warm()").map_err(|e| e.to_string())?;
            std::fs::create_dir_all(dir.join(".cargo")).map_err(|e| e.to_string())?;
            std::fs::write(dir.join(".cargo/config.toml"), &config).map_err(|e| e.to_string())?;
            std::fs::create_dir_all(dir.join("cargo-home")).map_err(|e| e.to_string())?;
            if !dir.join("Cargo.lock").exists() {
                let _ = std::fs::copy(seed.join("Cargo.lock"), dir.join("Cargo.lock"));
            }
            free.push(dir);
        }
        *self.free.lock().unwrap_or_else(|e| e.into_inner()) = free;
        Ok(())
    }

    /// Builds the warm-up program in every worker, so their dependencies are
    /// compiled before the first request.
    pub async fn warm(&self) -> Result<(), String> {
        let dirs = self.free.lock().unwrap_or_else(|e| e.into_inner()).clone();
        for dir in dirs {
            let start = Instant::now();
            let answer = self.build_in(&dir, WARM_SOURCE, "warm()", 0, &Pins::default(), Duration::from_secs(900)).await;
            if answer["ok"] != json!(true) {
                return Err(format!("warm-up build failed in {}: {answer}", dir.display()));
            }
            eprintln!("ferisc-web-server: {} ready in {:.0?}", dir.display(), start.elapsed());
        }
        Ok(())
    }

    /// Builds a request in a free worker; waits for one at most 30 s.
    pub async fn build(&self, r: &Request) -> Value {
        if r.source.len() > MAX_SOURCE {
            return failure(0, 0, format!("the source is over {} KiB", MAX_SOURCE / 1024));
        }
        let call = r.call.trim();
        if call.is_empty() || call.len() > 400 || call.contains(['\n', '\r']) {
            return failure(0, 0, "the call to build, one line: tx(8)");
        }
        let Ok(Ok(_slot)) = tokio::time::timeout(Duration::from_secs(30), self.slots.acquire()).await else {
            return failure(0, 0, "the build server is busy: try again");
        };
        // The worker goes back to the pool even when the request is dropped
        // half way (the browser went away): its processes die with it.
        let worker = Worker { dir: self.free.lock().unwrap_or_else(|e| e.into_inner()).pop().expect("a free worker per slot"), free: &self.free };
        self.build_in(&worker.dir, &r.source, call, r.clkdiv, &r.pins, self.config.build_timeout).await
    }

    async fn build_in(&self, dir: &Path, source: &str, call: &str, clkdiv: u16, pins: &Pins, timeout: Duration) -> Value {
        if let Err(e) = write_crate(dir, &self.cargo_toml(), source, call) {
            return failure(0, 0, format!("server: {e}"));
        }
        let lines = source.lines().count();
        let started = Instant::now();

        // Build.
        let cargo = self.toolchain.sysroot.join("bin/cargo");
        let mut command = self.command(dir, true, &cargo);
        command.args(["build", "--offline", "--quiet", "--message-format=json-diagnostic-rendered-ansi"]);
        let out = match run(command, timeout, None).await {
            Ok(out) => out,
            Err(e) => return failure(0, 0, format!("build: {e}")),
        };
        if !out.status.success() {
            let errors = cargo_errors(&String::from_utf8_lossy(&out.stdout), lines, call);
            if errors.is_empty() {
                let stderr = String::from_utf8_lossy(&out.stderr);
                return failure(0, 0, format!("cargo failed:\n{}", tail(&stderr, 40)));
            }
            return json!({ "ok": false, "errors": errors, "cargo": true });
        }
        let built = started.elapsed();

        // Run: the program builds itself and prints the answer.
        let bin = dir.join("target/debug/ferisc-user");
        let mut command = self.command(dir, false, &bin);
        for v in [u32::from(clkdiv), pins.out_base.into(), pins.set_base.into(), pins.side_base.into(), pins.in_base.into(), pins.jmp_pin.into()] {
            command.arg(v.to_string());
        }
        let out = match run(command, self.config.run_timeout, Some(1 << 30)).await {
            Ok(out) => out,
            Err(e) => return failure(0, 0, format!("the program did not finish building: {e} (an endless loop?)")),
        };
        if !out.status.success() {
            return panic_error(&String::from_utf8_lossy(&out.stderr), lines);
        }
        match serde_json::from_slice::<Value>(&out.stdout) {
            Ok(mut answer) => {
                answer["cargo"] = json!(true);
                answer["build_ms"] = json!(built.as_millis() as u64);
                answer
            }
            Err(e) => failure(0, 0, format!("server: unreadable answer: {e}")),
        }
    }

    /// `program` in `dir`, in the sandbox when there is one. `build`: cargo,
    /// which writes the worker's directory; otherwise the built program,
    /// which writes nothing.
    fn command(&self, dir: &Path, build: bool, program: &Path) -> Command {
        let bin = self.toolchain.sysroot.join("bin");
        let path = format!("{}:/usr/local/bin:/usr/bin:/bin:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
        let envs = [
            ("PATH", path),
            ("HOME", dir.display().to_string()),
            ("CARGO_HOME", dir.join("cargo-home").display().to_string()),
            ("RUSTC", bin.join("rustc").display().to_string()),
            ("CARGO_TERM_COLOR", "never".to_string()),
            ("RUST_BACKTRACE", "0".to_string()),
        ];
        let mut command = match self.config.sandbox {
            Sandbox::None => {
                let mut c = Command::new(program);
                c.env_clear();
                c
            }
            Sandbox::Bwrap => {
                let mut c = Command::new("bwrap");
                let s = |p: &Path| p.display().to_string();
                c.args(["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--tmpfs", "/tmp"]);
                // Hide every home directory, then show back what builds need.
                for hidden in ["/home", "/root"] {
                    if Path::new(hidden).exists() {
                        c.args(["--tmpfs", hidden]);
                    }
                }
                c.args(["--ro-bind", &s(&self.toolchain.sysroot), &s(&self.toolchain.sysroot)]);
                // The repository (the crates and the docs they include), but
                // not the other workers' sources.
                c.args(["--ro-bind", &s(&self.config.repo), &s(&self.config.repo)]);
                c.args(["--tmpfs", &s(&self.config.data)]);
                c.args(["--ro-bind", &s(&self.config.data.join("vendor")), &s(&self.config.data.join("vendor"))]);
                c.args([if build { "--bind" } else { "--ro-bind" }, &s(dir), &s(dir)]);
                c.args(["--chdir", &s(dir), "--unshare-all", "--die-with-parent", "--new-session", "--clearenv"]);
                for (k, v) in &envs {
                    c.args(["--setenv", k, v]);
                }
                c.arg("--").arg(program);
                c
            }
        };
        command.current_dir(dir).envs(envs).stdin(Stdio::null());
        command
    }
}

/// A worker crate taken from the pool, given back when dropped.
struct Worker<'a> {
    dir: PathBuf,
    free: &'a Mutex<Vec<PathBuf>>,
}

impl Drop for Worker<'_> {
    fn drop(&mut self) {
        let mut free = self.free.lock().unwrap_or_else(|e| e.into_inner());
        free.push(std::mem::take(&mut self.dir));
    }
}

/// Writes the crate of a request: Cargo.toml, src/main.rs, and the source
/// with the call appended as `__ferisc_build`.
fn write_crate(dir: &Path, cargo_toml: &str, source: &str, call: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dir.join("src"))?;
    write_if_changed(&dir.join("Cargo.toml"), cargo_toml)?;
    write_if_changed(&dir.join("src/main.rs"), TEMPLATE_MAIN)?;
    let program = format!(
        "{source}\n#[doc(hidden)]\n#[allow(dead_code)]\npub fn __ferisc_build() -> ::ferisc::Program {{\n    {call}\n}}\n"
    );
    std::fs::write(dir.join("src/program.rs"), program)
}

fn write_if_changed(path: &Path, text: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(path).ok().as_deref() != Some(text) {
        std::fs::write(path, text)?;
    }
    Ok(())
}

/// Runs `command` in its own process group, killed with it after `timeout`;
/// `memory` limits its address space (bytes).
async fn run(mut command: Command, timeout: Duration, memory: Option<u64>) -> Result<std::process::Output, String> {
    command.stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
    command.process_group(0);
    unsafe {
        command.pre_exec(move || {
            if let Some(bytes) = memory {
                let limit = libc::rlimit { rlim_cur: bytes, rlim_max: bytes };
                libc::setrlimit(libc::RLIMIT_AS, &limit);
            }
            Ok(())
        });
    }
    let child = command.spawn().map_err(|e| e.to_string())?;
    let pid = child.id();
    match tokio::time::timeout(timeout, child.wait_with_output()).await {
        Ok(out) => out.map_err(|e| e.to_string()),
        Err(_) => {
            if let Some(pid) = pid {
                unsafe { libc::kill(-(pid as i32), libc::SIGKILL) };
            }
            Err(format!("stopped after {} s", timeout.as_secs()))
        }
    }
}

/// rustc's errors in cargo's JSON messages: those in the page's source by
/// line, those in the appended call at line 0. Each also carries what the
/// page needs to show it like a terminal does: `title` and `code`, `marks`
/// (spans to underline, the primary first), `fixes` (rustc's suggestions,
/// as edits of the source) and `rendered` (rustc's own text, ANSI colours).
fn cargo_errors(stdout: &str, lines: usize, call: &str) -> Vec<Value> {
    let mut errors = Vec::new();
    for line in stdout.lines() {
        let Ok(m) = serde_json::from_str::<Value>(line) else { continue };
        if m["reason"] != "compiler-message" || m["message"]["level"] != "error" {
            continue;
        }
        let msg = &m["message"];
        let title = msg["message"].as_str().unwrap_or("").to_string();
        if title.starts_with("aborting due to") {
            continue;
        }
        let code = msg["code"]["code"].as_str().unwrap_or("");
        let in_source = |s: &&Value| s["file_name"] == "src/program.rs" && s["line_end"].as_u64().is_some_and(|l| l as usize <= lines);
        let spans: Vec<&Value> = msg["spans"].as_array().into_iter().flatten().filter(in_source).collect();
        let mut marks: Vec<Value> = spans.iter().map(|s| mark(s)).collect();
        marks.sort_by_key(|m| m["primary"] != true);
        let primary = msg["spans"].as_array().into_iter().flatten().find(|s| s["is_primary"] == true && s["file_name"] == "src/program.rs");
        let (mut l, mut c) = primary
            .map(|s| (s["line_start"].as_u64().unwrap_or(0) as usize, s["column_start"].as_u64().unwrap_or(0) as usize))
            .unwrap_or((0, 0));
        let label = primary.and_then(|s| s["label"].as_str()).filter(|t| !t.is_empty());
        let mut message = title.clone();
        if let Some(label) = label {
            message = format!("{message}: {label}");
        }
        if l > lines {
            message = format!("in the call `{call}`: {message}");
            (l, c) = (0, 0);
        }
        let mut notes = Vec::new();
        let mut fixes = Vec::new();
        for child in msg["children"].as_array().into_iter().flatten() {
            let Some(t) = child["message"].as_str() else { continue };
            notes.push(format!("{}: {t}", child["level"].as_str().unwrap_or("note")));
            // One fix per suggestion rustc would apply: every edit inside the source.
            let edits: Vec<&Value> = child["spans"].as_array().into_iter().flatten().filter(|s| s["suggested_replacement"].is_string()).collect();
            if !edits.is_empty() && edits.iter().all(in_source) {
                let edits: Vec<Value> = edits.iter().map(|s| json!({
                    "line": s["line_start"], "column": s["column_start"],
                    "end_line": s["line_end"], "end_column": s["column_end"],
                    "text": s["suggested_replacement"],
                })).collect();
                let what = edits.iter().map(|e| e["text"].as_str().unwrap_or("").trim().to_string()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ");
                let label = if what.is_empty() || what.len() > 40 || t.contains(&format!("`{what}`")) { t.to_string() } else { format!("{t}: `{what}`") };
                fixes.push(json!({ "label": label, "edits": edits }));
            }
        }
        if !notes.is_empty() {
            message = format!("{message}\n{}", notes.join("\n"));
        }
        let rendered = msg["rendered"].as_str().unwrap_or("").replace("src/program.rs", "program.rs");
        errors.push(json!({
            "line": l,
            "column": c,
            "message": message,
            "title": title,
            "code": code,
            "marks": marks,
            "fixes": fixes,
            "rendered": rendered,
        }));
    }
    errors
}

fn mark(s: &Value) -> Value {
    json!({
        "line": s["line_start"], "column": s["column_start"],
        "end_line": s["line_end"], "end_column": s["column_end"],
        "label": s["label"].as_str().unwrap_or(""),
        "primary": s["is_primary"] == true,
    })
}

/// A panic while the program builds (a failed `assert!`), at its line.
fn panic_error(stderr: &str, lines: usize) -> Value {
    // thread 'main' panicked at src/program.rs:12:5:
    // message
    let mut out = stderr.lines();
    while let Some(line) = out.next() {
        if let Some(at) = line.split("panicked at ").nth(1) {
            let at = at.trim_end_matches(':');
            let message: Vec<&str> = out.by_ref().take_while(|l| !l.starts_with("note:")).collect();
            let message = message.join("\n");
            let mut parts = at.rsplitn(3, ':');
            let (column, line, file) = (parts.next(), parts.next(), parts.next());
            let (l, c) = match (file, line.and_then(|v| v.parse().ok()), column.and_then(|v| v.parse().ok())) {
                (Some("src/program.rs"), Some(l), Some(c)) if l <= lines => (l, c),
                _ => (0, 0),
            };
            let place = if l == 0 { format!(" (at {at})") } else { String::new() };
            return failure(l, c, format!("{message}{place}"));
        }
    }
    failure(0, 0, format!("the program failed:\n{}", tail(stderr, 20)))
}

fn tail(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panics_point_at_their_line() {
        let e = panic_error("thread 'main' panicked at src/program.rs:12:5:\nblink: half of 1 to 32 steps\nnote: run with `RUST_BACKTRACE=1`\n", 20);
        assert_eq!(e["errors"][0]["line"], 12);
        assert_eq!(e["errors"][0]["column"], 5);
        assert_eq!(e["errors"][0]["message"], "blink: half of 1 to 32 steps");
        let e = panic_error("thread 'main' panicked at /x/builder.rs:3:1:\ndelay too long\n", 20);
        assert_eq!(e["errors"][0]["line"], 0);
        assert!(e["errors"][0]["message"].as_str().unwrap().contains("at /x/builder.rs:3:1"));
    }

    #[test]
    fn compiler_errors_by_line_and_in_the_call() {
        let msg = |file: &str, line: u32| {
            json!({ "reason": "compiler-message", "message": {
                "level": "error", "message": "cannot find value `q`", "rendered": "error...",
                "spans": [{ "is_primary": true, "file_name": file, "line_start": line, "column_start": 9, "label": "not found" }],
                "children": [{ "level": "help", "message": "a local variable with a similar name exists" }]
            }})
            .to_string()
        };
        let out = [msg("src/program.rs", 4), msg("src/program.rs", 30), json!({"reason": "build-finished"}).to_string()].join("\n");
        let errors = cargo_errors(&out, 10, "tx(8)");
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0]["line"], 4);
        assert_eq!(errors[0]["message"], "cannot find value `q`: not found\nhelp: a local variable with a similar name exists");
        assert_eq!(errors[1]["line"], 0);
        assert!(errors[1]["message"].as_str().unwrap().starts_with("in the call `tx(8)`"));
    }
}
