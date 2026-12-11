use axum::{routing::get, Json, Router};
use serde::Serialize;
use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize)]
struct ApiResponse {
    status: &'static str,
    service: &'static str,
    language: &'static str,
    container: String,
    timestamp: u64,
}

async fn root() -> Json<ApiResponse> {
    let container = env::var("HOSTNAME").unwrap_or_else(|_| "dori-api".to_string());
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    Json(ApiResponse {
        status: "ok",
        service: "dori-api",
        language: "rust",
        container,
        timestamp,
    })
}

async fn health() -> &'static str {
    "OK"
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/api", get(root))
        .route("/api/", get(root))
        .route("/health", get(health))
        .route("/api/health", get(health));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:80").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
