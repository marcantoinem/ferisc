use crate::builds::{Config, Failure, ProgramBuilder, Request, Sandbox};
use axum::Router;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::{get, post};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

/// What a request holds beside its source.
const REQUEST_EXTRA_BYTES: usize = 64 * 1024;

/// Serves the page, and builds its programs once the workers are ready:
/// until then `/api/info` says so, and the page builds in the browser.
pub struct Server {
    config: Config,
    dist: PathBuf,
}

/// What the handlers share.
struct BuildService {
    sandbox: Sandbox,
    /// Empty while the workers warm up; an error when they cannot build.
    builder: OnceLock<Result<ProgramBuilder, String>>,
}

impl Server {
    /// `dist`: the page's files.
    pub fn new(config: Config, dist: PathBuf) -> Self {
        Server { config, dist }
    }

    /// Serves on an address `host:port`, for ever.
    ///
    /// # Errors
    ///
    /// When it cannot listen there.
    pub async fn serve(self, address: &str) -> Result<(), String> {
        let service = Arc::new(BuildService {
            sandbox: self.config.sandbox,
            builder: OnceLock::new(),
        });
        // Setup (vendoring on the first start) and warm-up in the background.
        tokio::spawn(prepare(service.clone(), self.config));
        let router = Router::new()
            .route("/api/info", get(info))
            .route("/api/build", post(build))
            .layer(DefaultBodyLimit::max(
                Request::MAX_SOURCE_BYTES + REQUEST_EXTRA_BYTES,
            ))
            .fallback_service(ServeDir::new(&self.dist))
            .with_state(service);
        let listener = TcpListener::bind(address).await;
        let listener = listener.map_err(|error| format!("cannot listen on {address}: {error}"))?;
        let dist = self.dist.display();
        eprintln!("ferisc-web-server: http://{address}/ (page from {dist})");
        axum::serve(listener, router)
            .await
            .map_err(|error| error.to_string())
    }
}

async fn prepare(service: Arc<BuildService>, config: Config) {
    let builder = warm_builder(config).await;
    match service.builder.get_or_init(|| builder) {
        Ok(builder) => eprintln!("ferisc-web-server: builds with {}", builder.version()),
        Err(error) => eprintln!("ferisc-web-server: cannot build Rust programs: {error}"),
    }
}

async fn warm_builder(config: Config) -> Result<ProgramBuilder, String> {
    let builder = ProgramBuilder::new(config).await?;
    builder.warm().await?;
    Ok(builder)
}

async fn info(State(service): State<Arc<BuildService>>) -> Json<Value> {
    let sandbox = service.sandbox.as_name();
    Json(match service.builder.get() {
        None => json!({ "cargo": false, "state": "warming", "sandbox": sandbox }),
        Some(Ok(builder)) => json!({
            "cargo": true, "state": "ready", "rustc": builder.version(), "sandbox": sandbox,
        }),
        Some(Err(error)) => json!({
            "cargo": false, "state": "failed", "error": error, "sandbox": sandbox,
        }),
    })
}

async fn build(
    State(service): State<Arc<BuildService>>,
    Json(request): Json<Request>,
) -> (StatusCode, Json<Value>) {
    match service.builder.get() {
        Some(Ok(builder)) => (StatusCode::OK, Json(builder.build(&request).await)),
        _ => not_ready(),
    }
}

fn not_ready() -> (StatusCode, Json<Value>) {
    let failure = Failure::from_message("the build server is not ready");
    (StatusCode::SERVICE_UNAVAILABLE, Json(failure.to_value()))
}
