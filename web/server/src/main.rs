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

mod builder;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Json};
use axum::routing::{get, post};
use axum::Router;
use builder::{Builder, Config, Request, Sandbox};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::OnceCell;
use tower_http::services::ServeDir;

struct App {
    builder: OnceCell<Result<Builder, String>>,
    sandbox: Sandbox,
}

fn usage() -> ! {
    eprintln!(
        "usage: ferisc-web-server [--listen ADDR:PORT] [--dist DIR] [--data DIR] [--repo DIR] \
         [--workers N] [--sandbox auto|bwrap|none] [--build-timeout S] [--run-timeout S]"
    );
    std::process::exit(2)
}

#[tokio::main]
async fn main() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut listen = "127.0.0.1:8080".to_string();
    let mut dist = None;
    let mut data = None;
    let mut repo = repo.canonicalize().unwrap_or(repo);
    let mut workers = 2;
    let mut sandbox = "auto".to_string();
    let (mut build_timeout, mut run_timeout) = (120, 10);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().unwrap_or_else(|| usage());
        match arg.as_str() {
            "--listen" => listen = value(),
            "--dist" => dist = Some(PathBuf::from(value())),
            "--data" => data = Some(PathBuf::from(value())),
            "--repo" => repo = PathBuf::from(value()),
            "--workers" => workers = value().parse().unwrap_or_else(|_| usage()),
            "--sandbox" => sandbox = value(),
            "--build-timeout" => build_timeout = value().parse().unwrap_or_else(|_| usage()),
            "--run-timeout" => run_timeout = value().parse().unwrap_or_else(|_| usage()),
            _ => usage(),
        }
    }
    let has_bwrap = std::process::Command::new("bwrap")
        .args(["--ro-bind", "/", "/", "--unshare-all", "--die-with-parent", "true"])
        .status()
        .is_ok_and(|s| s.success());
    let sandbox = match sandbox.as_str() {
        "none" => Sandbox::None,
        "bwrap" if has_bwrap => Sandbox::Bwrap,
        "bwrap" => {
            eprintln!("ferisc-web-server: bwrap (bubblewrap) does not work here");
            std::process::exit(1)
        }
        "auto" if has_bwrap => Sandbox::Bwrap,
        "auto" => {
            eprintln!(
                "ferisc-web-server: WARNING no bubblewrap sandbox: programs build and run as this \
                 user. Keep the server private, or install bubblewrap."
            );
            Sandbox::None
        }
        _ => usage(),
    };
    let config = Config {
        data: data.unwrap_or_else(|| repo.join("web/server/data")),
        repo: repo.clone(),
        workers: workers.max(1),
        sandbox,
        build_timeout: Duration::from_secs(build_timeout),
        run_timeout: Duration::from_secs(run_timeout),
    };
    let dist = dist.unwrap_or_else(|| repo.join("web/dist"));
    std::fs::create_dir_all(&config.data).expect("data directory");
    let config = Config { data: config.data.canonicalize().unwrap(), ..config };

    let app = Arc::new(App { builder: OnceCell::new(), sandbox });
    // Setup (vendoring on the first start) and warm-up in the background:
    // the page builds in the browser until /api/info says ready.
    {
        let app = app.clone();
        tokio::spawn(async move {
            let builder = app
                .builder
                .get_or_init(|| async move {
                    let builder = Builder::new(config).await?;
                    builder.warm().await?;
                    Ok(builder)
                })
                .await;
            match builder {
                Ok(b) => eprintln!("ferisc-web-server: builds with {}", b.version()),
                Err(e) => eprintln!("ferisc-web-server: cannot build Rust programs: {e}"),
            }
        });
    }

    let router = Router::new()
        .route("/api/info", get(info))
        .route("/api/build", post(build))
        .layer(DefaultBodyLimit::max(builder::MAX_SOURCE + 64 * 1024))
        .fallback_service(ServeDir::new(&dist))
        .with_state(app);
    let listener = tokio::net::TcpListener::bind(&listen).await.unwrap_or_else(|e| {
        eprintln!("ferisc-web-server: cannot listen on {listen}: {e}");
        std::process::exit(1)
    });
    eprintln!("ferisc-web-server: http://{listen}/ (page from {})", dist.display());
    axum::serve(listener, router).await.unwrap();
}

async fn info(State(app): State<Arc<App>>) -> Json<Value> {
    let sandbox = match app.sandbox {
        Sandbox::Bwrap => "bwrap",
        Sandbox::None => "none",
    };
    Json(match app.builder.get() {
        None => json!({ "cargo": false, "state": "warming", "sandbox": sandbox }),
        Some(Ok(b)) => json!({ "cargo": true, "state": "ready", "rustc": b.version(), "sandbox": sandbox }),
        Some(Err(e)) => json!({ "cargo": false, "state": "failed", "error": e, "sandbox": sandbox }),
    })
}

async fn build(State(app): State<Arc<App>>, Json(request): Json<Request>) -> impl IntoResponse {
    match app.builder.get() {
        Some(Ok(b)) => (StatusCode::OK, Json(b.build(&request).await)),
        _ => (StatusCode::SERVICE_UNAVAILABLE, Json(builder::failure(0, 0, "the build server is not ready"))),
    }
}
