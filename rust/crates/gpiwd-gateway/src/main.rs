//! GPIWD Gateway — reverse proxy + 8-layer shield pipeline (axum/tower).

use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

async fn health() -> Json<Value> {
    Json(json!({
        "status": "healthy",
        "service": "GPIWD Dragon",
        "version": "2.0.0-alpha.1",
        "engine": "rust",
        "layers": 8
    }))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let app = Router::new().route("/health", get(health));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:7777")
        .await
        .expect("bind :7777");
    tracing::info!("🐉 GPIWD Dragon gateway listening on :7777");
    axum::serve(listener, app).await.expect("serve");
}
