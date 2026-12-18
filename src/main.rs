mod compare;

use axum::{routing::{get, post}, Json, Router};
use serde::Serialize;
use std::net::SocketAddr;

#[derive(Serialize)]
struct Health {
    status: &'static str,
    mode: &'static str,
    capture_active: bool,
    compare_api: bool,
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        mode: "passive",
        capture_active: false,
        compare_api: true,
    })
}

async fn compare_sessions(
    Json(input): Json<compare::Sessions>,
) -> Json<compare::Difference> {
    Json(compare::compare(input))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let addr: SocketAddr = std::env::var("ENTITLEMENT_ADMIN_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8080".into())
        .parse()?;

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/compare", post(compare_sessions));

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "Management listener started");

    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;

    Ok(())
}
