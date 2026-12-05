mod arena;
mod uci_loop;

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use bot_engine::{BotConfig, CapivaraEngine, SqliteRepository};

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    let mut db_path = PathBuf::from("capivara.db");
    let mut i = 1;
    let mut subcommand: Option<String> = None;
    let mut games: usize = 100;
    let mut max_plies: usize = 200;

    while i < args.len() {
        match args[i].as_str() {
            "--db" if i + 1 < args.len() => {
                db_path = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--games" if i + 1 < args.len() => {
                games = args[i + 1].parse().unwrap_or(100);
                i += 2;
            }
            "--max-plies" if i + 1 < args.len() => {
                max_plies = args[i + 1].parse().unwrap_or(200);
                i += 2;
            }
            "uci" | "train" | "bench" | "stats" => {
                subcommand = Some(args[i].clone());
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }

    let repo = Arc::new(SqliteRepository::connect(&db_path).await?);
    let engine = CapivaraEngine::load(repo, BotConfig::default()).await?;

    match subcommand.as_deref() {
        Some("train") => arena::cmd_train(&engine, games, max_plies).await?,
        Some("bench") => arena::cmd_bench(&engine, games, max_plies).await?,
        Some("stats") => arena::cmd_stats(&engine).await?,
        _ => uci_loop::run_uci(&engine).await?,
    }

    Ok(())
}
