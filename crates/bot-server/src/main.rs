mod anti_abuse;
mod server;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{atomic::AtomicU64, Arc};

use anyhow::Result;
use bot_engine::{BotConfig, CapivaraEngine, SqliteRepository};
use dashmap::DashMap;
use tokio::sync::broadcast;

use crate::anti_abuse::AntiAbuseGuard;
use crate::server::{build_router, ServerState};

#[tokio::main]
async fn main() -> Result<()> {
    let port: u16 = std::env::var("CAPIVARA_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);
    let db_path = PathBuf::from(
        std::env::var("CAPIVARA_DB").unwrap_or_else(|_| "capivara_public.db".to_string()),
    );
    let snapshots_dir = PathBuf::from(
        std::env::var("CAPIVARA_SNAPSHOTS").unwrap_or_else(|_| "snapshots".to_string()),
    );
    let static_dir = PathBuf::from(
        std::env::var("CAPIVARA_WEB_DIST").unwrap_or_else(|_| "apps/web/dist".to_string()),
    );

    let repo = Arc::new(SqliteRepository::connect(&db_path).await?);
    let engine = Arc::new(CapivaraEngine::load(repo.clone(), BotConfig::default()).await?);
    let (events_tx, _) = broadcast::channel(256);

    let state = ServerState {
        engine,
        repo,
        sessions: Arc::new(DashMap::new()),
        guard: Arc::new(AntiAbuseGuard::default()),
        events_tx,
        snapshots_dir,
        completed_counter: Arc::new(AtomicU64::new(0)),
    };

    let app = build_router(state, Some(static_dir));
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Capivara Bot Web Server rodando em http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
