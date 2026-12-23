use std::net::SocketAddr;

use frank_api::app::{build_router_with_origins, parse_allowed_origins};
use frank_api::firestore::FirestoreService;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let log_level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| "error".to_owned());
    let filter = EnvFilter::try_new(log_level).unwrap_or_else(|_| EnvFilter::new("error"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .init();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8000);

    let allowed_origins =
        std::env::var("ALLOWED_ORIGINS").map_or_default(|raw| parse_allowed_origins(&raw));
    let firestore = FirestoreService::from_env().await?;
    let router = build_router_with_origins(firestore, allowed_origins);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!(%addr, "Server running");
    axum::serve(listener, router).await?;
    Ok(())
}
