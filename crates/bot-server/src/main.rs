mod anti_abuse;
mod server;

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{atomic::AtomicU64, Arc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::Result;
use bot_engine::{
    BotConfig, BotRepository, CapivaraEngine, PostgresRepository, SqliteRepository,
};
use dashmap::DashMap;
use tokio::sync::broadcast;

use crate::anti_abuse::AntiAbuseGuard;
use crate::server::{build_router, ServerState};

fn prune_old_snapshots(dir: &Path, keep: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(SystemTime, PathBuf)> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("capivara_snap_") && name.ends_with(".db") {
                let mtime = e.metadata().ok()?.modified().ok()?;
                Some((mtime, e.path()))
            } else {
                None
            }
        })
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, path) in files.into_iter().skip(keep) {
        let _ = std::fs::remove_file(path);
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let port: u16 = std::env::var("CAPIVARA_PORT")
        .or_else(|_| std::env::var("PORT"))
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
    let snapshot_interval_secs: u64 = std::env::var("CAPIVARA_SNAPSHOT_INTERVAL_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(6 * 3600);

    let (repo, sqlite_repo): (Arc<dyn BotRepository>, Option<Arc<SqliteRepository>>) =
        match std::env::var("DATABASE_URL") {
            Ok(url) if url.starts_with("postgres://") || url.starts_with("postgresql://") => {
                println!("Conectando ao PostgreSQL (DATABASE_URL)...");
                let pg = Arc::new(PostgresRepository::connect(&url).await?);
                (pg, None)
            }
            _ => {
                println!("Usando SQLite local em {:?}...", db_path);
                let sq = Arc::new(SqliteRepository::connect(&db_path).await?);
                (sq.clone(), Some(sq))
            }
        };

    let engine = Arc::new(CapivaraEngine::load(repo, BotConfig::default()).await?);
    let (events_tx, _) = broadcast::channel(256);

    if snapshot_interval_secs > 0 {
        if let Some(bg_repo) = sqlite_repo.clone() {
            let bg_dir = snapshots_dir.clone();
            tokio::spawn(async move {
                let mut ticker = tokio::time::interval(Duration::from_secs(snapshot_interval_secs));
                ticker.tick().await; // pula disparo imediato na inicializacao
                loop {
                    ticker.tick().await;
                    if std::fs::create_dir_all(&bg_dir).is_ok() {
                        let ts = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map(|d| d.as_secs())
                            .unwrap_or(0);
                        let snap_file = bg_dir.join(format!("capivara_snap_{}.db", ts));
                        if bg_repo.create_snapshot(&snap_file).await.is_ok() {
                            let _ = std::fs::copy(&snap_file, bg_dir.join("capivara_latest.db"));
                            prune_old_snapshots(&bg_dir, 10);
                        }
                    }
                }
            });
        }
    }

    let state = ServerState {
        engine,
        sqlite_repo,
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
