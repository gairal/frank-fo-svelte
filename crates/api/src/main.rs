use std::net::SocketAddr;

use frank_api::app::build_router;
use frank_api::config::AppConfig;
use frank_api::firestore::FirestoreService;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let config = AppConfig::from_env();
    let filter = EnvFilter::try_new(&config.log_level).unwrap_or_else(|_| EnvFilter::new("error"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .init();

    let firestore = FirestoreService::from_config(&config.firestore).await?;
    let router = build_router(firestore, config.allowed_origins, config.cache_ttl);
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!(%addr, "Server running");
    axum::serve(listener, router).await?;
    Ok(())
}
