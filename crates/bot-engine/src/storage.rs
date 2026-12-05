use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::{PgPool, Row, SqlitePool};
use tokio::sync::Mutex;

use crate::policy::StateStats;
use crate::pst::PstModel;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameHistoryRecord {
    pub played_at: i64,
    pub white: String,
    pub black: String,
    pub result: String,
    pub termination: String,
    pub plies: i64,
    pub duration_ms: i64,
    pub uci_moves: String,
    pub bot_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameHistoryEntry {
    pub id: i64,
    pub played_at: i64,
    pub white: String,
    pub black: String,
    pub result: String,
    pub termination: String,
    pub plies: i64,
    pub duration_ms: i64,
    pub uci_moves: String,
    pub bot_version: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EngineSummary {
    pub unique_positions: u64,
    pub games_trained: u64,
    pub total_games_recorded: u64,
}

#[async_trait]
pub trait BotRepository: Send + Sync {
    async fn load_all_stats(&self) -> Result<Vec<(u64, StateStats)>>;
    async fn load_pst_model(&self) -> Result<Option<(PstModel, u64)>>;
    async fn commit_game_learning(
        &self,
        stats_updates: &[(u64, StateStats)],
        pst: &PstModel,
        games_trained: u64,
        history: &GameHistoryRecord,
    ) -> Result<()>;
    async fn stats_summary(&self) -> Result<EngineSummary>;
    async fn list_recent_games(&self, limit: i64) -> Result<Vec<GameHistoryEntry>>;
}

/// Implementacao em memoria para testes rapidos sem disco.
#[derive(Default)]
pub struct InMemoryRepository {
    inner: Mutex<InMemoryState>,
}

#[derive(Default)]
struct InMemoryState {
    stats: HashMap<u64, StateStats>,
    pst: Option<(PstModel, u64)>,
    history: Vec<GameHistoryRecord>,
}

#[async_trait]
impl BotRepository for InMemoryRepository {
    async fn load_all_stats(&self) -> Result<Vec<(u64, StateStats)>> {
        let g = self.inner.lock().await;
        Ok(g.stats.iter().map(|(&k, &v)| (k, v)).collect())
    }

    async fn load_pst_model(&self) -> Result<Option<(PstModel, u64)>> {
        let g = self.inner.lock().await;
        Ok(g.pst.clone())
    }

    async fn commit_game_learning(
        &self,
        stats_updates: &[(u64, StateStats)],
        pst: &PstModel,
        games_trained: u64,
        history: &GameHistoryRecord,
    ) -> Result<()> {
        let mut g = self.inner.lock().await;
        for &(h, st) in stats_updates {
            g.stats.insert(h, st);
        }
        g.pst = Some((pst.clone(), games_trained));
        g.history.push(history.clone());
        Ok(())
    }

    async fn stats_summary(&self) -> Result<EngineSummary> {
        let g = self.inner.lock().await;
        Ok(EngineSummary {
            unique_positions: g.stats.len() as u64,
            games_trained: g.pst.as_ref().map(|x| x.1).unwrap_or(0),
            total_games_recorded: g.history.len() as u64,
        })
    }

    async fn list_recent_games(&self, limit: i64) -> Result<Vec<GameHistoryEntry>> {
        let g = self.inner.lock().await;
        let max = limit.max(0) as usize;
        Ok(g.history
            .iter()
            .enumerate()
            .rev()
            .take(max)
            .map(|(i, r)| GameHistoryEntry {
                id: (i + 1) as i64,
                played_at: r.played_at,
                white: r.white.clone(),
                black: r.black.clone(),
                result: r.result.clone(),
                termination: r.termination.clone(),
                plies: r.plies,
                duration_ms: r.duration_ms,
                uci_moves: r.uci_moves.clone(),
                bot_version: r.bot_version.clone(),
            })
            .collect())
    }
}

/// Repositorio persistente usando SQLite em modo WAL com transacoes em lote.
pub struct SqliteRepository {
    pool: SqlitePool,
}

impl SqliteRepository {
    pub async fn connect(db_path: impl AsRef<Path>) -> Result<Self> {
        let opts = SqliteConnectOptions::new()
            .filename(db_path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .busy_timeout(Duration::from_secs(5));

        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(opts)
            .await?;

        let repo = Self { pool };
        repo.migrate().await?;
        Ok(repo)
    }

    async fn migrate(&self) -> Result<()> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS state_stats (
                zobrist_hash INTEGER PRIMARY KEY,
                visits INTEGER NOT NULL,
                reward_sum REAL NOT NULL,
                updated_at INTEGER NOT NULL
            )",
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS model_weights (
                model_key TEXT PRIMARY KEY,
                weights_json TEXT NOT NULL,
                games_trained INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            )",
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS games_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                played_at INTEGER NOT NULL,
                white TEXT NOT NULL,
                black TEXT NOT NULL,
                result TEXT NOT NULL,
                termination TEXT NOT NULL,
                plies INTEGER NOT NULL,
                duration_ms INTEGER NOT NULL,
                uci_moves TEXT NOT NULL,
                bot_version TEXT NOT NULL
            )",
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

#[async_trait]
impl BotRepository for SqliteRepository {
    async fn load_all_stats(&self) -> Result<Vec<(u64, StateStats)>> {
        let rows = sqlx::query("SELECT zobrist_hash, visits, reward_sum FROM state_stats")
            .fetch_all(&self.pool)
            .await?;

        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            let raw_hash: i64 = row.try_get("zobrist_hash")?;
            let visits: i64 = row.try_get("visits")?;
            let reward_sum: f64 = row.try_get("reward_sum")?;
            out.push((
                raw_hash as u64,
                StateStats {
                    visits: visits.max(0) as u64,
                    reward_sum,
                },
            ));
        }
        Ok(out)
    }

    async fn load_pst_model(&self) -> Result<Option<(PstModel, u64)>> {
        let row = sqlx::query(
            "SELECT weights_json, games_trained FROM model_weights WHERE model_key = 'pst_v1'",
        )
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(r) => {
                let json: String = r.try_get("weights_json")?;
                let games: i64 = r.try_get("games_trained")?;
                let model: PstModel = serde_json::from_str(&json)?;
                Ok(Some((model, games.max(0) as u64)))
            }
            None => Ok(None),
        }
    }

    async fn commit_game_learning(
        &self,
        stats_updates: &[(u64, StateStats)],
        pst: &PstModel,
        games_trained: u64,
        history: &GameHistoryRecord,
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        for &(hash, st) in stats_updates {
            sqlx::query(
                "INSERT INTO state_stats (zobrist_hash, visits, reward_sum, updated_at)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(zobrist_hash) DO UPDATE SET
                   visits = excluded.visits,
                   reward_sum = excluded.reward_sum,
                   updated_at = excluded.updated_at",
            )
            .bind(hash as i64)
            .bind(st.visits as i64)
            .bind(st.reward_sum)
            .bind(history.played_at)
            .execute(&mut *tx)
            .await?;
        }

        let weights_json = serde_json::to_string(pst)?;
        sqlx::query(
            "INSERT INTO model_weights (model_key, weights_json, games_trained, updated_at)
             VALUES ('pst_v1', ?1, ?2, ?3)
             ON CONFLICT(model_key) DO UPDATE SET
               weights_json = excluded.weights_json,
               games_trained = excluded.games_trained,
               updated_at = excluded.updated_at",
        )
        .bind(weights_json)
        .bind(games_trained as i64)
        .bind(history.played_at)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "INSERT INTO games_history
             (played_at, white, black, result, termination, plies, duration_ms, uci_moves, bot_version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )
        .bind(history.played_at)
        .bind(&history.white)
        .bind(&history.black)
        .bind(&history.result)
        .bind(&history.termination)
        .bind(history.plies)
        .bind(history.duration_ms)
        .bind(&history.uci_moves)
        .bind(&history.bot_version)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    async fn stats_summary(&self) -> Result<EngineSummary> {
        let count_row = sqlx::query("SELECT COUNT(*) as cnt FROM games_history")
            .fetch_one(&self.pool)
            .await?;
        let total_games: i64 = count_row.try_get("cnt")?;
        Ok(EngineSummary {
            unique_positions: 0,
            games_trained: 0,
            total_games_recorded: total_games.max(0) as u64,
        })
    }

    async fn list_recent_games(&self, limit: i64) -> Result<Vec<GameHistoryEntry>> {
        let rows = sqlx::query(
            "SELECT id, played_at, white, black, result, termination, plies, duration_ms, uci_moves, bot_version
             FROM games_history
             ORDER BY id DESC
             LIMIT ?1",
        )
        .bind(limit.max(1))
        .fetch_all(&self.pool)
        .await?;

        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(GameHistoryEntry {
                id: r.try_get("id")?,
                played_at: r.try_get("played_at")?,
                white: r.try_get("white")?,
                black: r.try_get("black")?,
                result: r.try_get("result")?,
                termination: r.try_get("termination")?,
                plies: r.try_get("plies")?,
                duration_ms: r.try_get("duration_ms")?,
                uci_moves: r.try_get("uci_moves")?,
                bot_version: r.try_get("bot_version")?,
            });
        }
        Ok(out)
    }
}

impl SqliteRepository {
    /// Cria um snapshot consistente do banco SQLite usando `VACUUM INTO`.
    pub async fn create_snapshot(&self, dest_path: &Path) -> Result<()> {
        if dest_path.exists() {
            let _ = std::fs::remove_file(dest_path);
        }
        let path_str = dest_path.to_string_lossy().to_string();
        sqlx::query("VACUUM INTO ?1")
            .bind(path_str)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

/// Repositorio persistente em PostgreSQL (compativel com Neon / Render / Supabase).
pub struct PostgresRepository {
    pool: PgPool,
}

impl PostgresRepository {
    pub async fn connect(database_url: &str) -> Result<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(10))
            .connect(database_url)
            .await?;
        let repo = Self { pool };
        repo.migrate().await?;
        Ok(repo)
    }

    async fn migrate(&self) -> Result<()> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS state_stats (
                zobrist_hash BIGINT PRIMARY KEY,
                visits BIGINT NOT NULL,
                reward_sum DOUBLE PRECISION NOT NULL,
                updated_at BIGINT NOT NULL
            )",
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS model_weights (
                model_key TEXT PRIMARY KEY,
                weights_json TEXT NOT NULL,
                games_trained BIGINT NOT NULL,
                updated_at BIGINT NOT NULL
            )",
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS games_history (
                id BIGSERIAL PRIMARY KEY,
                played_at BIGINT NOT NULL,
                white TEXT NOT NULL,
                black TEXT NOT NULL,
                result TEXT NOT NULL,
                termination TEXT NOT NULL,
                plies BIGINT NOT NULL,
                duration_ms BIGINT NOT NULL,
                uci_moves TEXT NOT NULL,
                bot_version TEXT NOT NULL
            )",
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

#[async_trait]
impl BotRepository for PostgresRepository {
    async fn load_all_stats(&self) -> Result<Vec<(u64, StateStats)>> {
        let rows = sqlx::query("SELECT zobrist_hash, visits, reward_sum FROM state_stats")
            .fetch_all(&self.pool)
            .await?;

        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            let raw_hash: i64 = row.try_get("zobrist_hash")?;
            let visits: i64 = row.try_get("visits")?;
            let reward_sum: f64 = row.try_get("reward_sum")?;
            out.push((
                raw_hash as u64,
                StateStats {
                    visits: visits.max(0) as u64,
                    reward_sum,
                },
            ));
        }
        Ok(out)
    }

    async fn load_pst_model(&self) -> Result<Option<(PstModel, u64)>> {
        let row = sqlx::query(
            "SELECT weights_json, games_trained FROM model_weights WHERE model_key = 'pst_v1'",
        )
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(r) => {
                let json: String = r.try_get("weights_json")?;
                let games: i64 = r.try_get("games_trained")?;
                let model: PstModel = serde_json::from_str(&json)?;
                Ok(Some((model, games.max(0) as u64)))
            }
            None => Ok(None),
        }
    }

    async fn commit_game_learning(
        &self,
        stats_updates: &[(u64, StateStats)],
        pst: &PstModel,
        games_trained: u64,
        history: &GameHistoryRecord,
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        if !stats_updates.is_empty() {
            let mut hashes = Vec::with_capacity(stats_updates.len());
            let mut visits = Vec::with_capacity(stats_updates.len());
            let mut rewards = Vec::with_capacity(stats_updates.len());
            for &(h, st) in stats_updates {
                hashes.push(h as i64);
                visits.push(st.visits as i64);
                rewards.push(st.reward_sum);
            }

            sqlx::query(
                "INSERT INTO state_stats (zobrist_hash, visits, reward_sum, updated_at)
                 SELECT h, v, r, $4
                 FROM UNNEST($1::BIGINT[], $2::BIGINT[], $3::DOUBLE PRECISION[]) AS t(h, v, r)
                 ON CONFLICT(zobrist_hash) DO UPDATE SET
                   visits = EXCLUDED.visits,
                   reward_sum = EXCLUDED.reward_sum,
                   updated_at = EXCLUDED.updated_at",
            )
            .bind(&hashes)
            .bind(&visits)
            .bind(&rewards)
            .bind(history.played_at)
            .execute(&mut *tx)
            .await?;
        }

        let weights_json = serde_json::to_string(pst)?;
        sqlx::query(
            "INSERT INTO model_weights (model_key, weights_json, games_trained, updated_at)
             VALUES ('pst_v1', $1, $2, $3)
             ON CONFLICT(model_key) DO UPDATE SET
               weights_json = EXCLUDED.weights_json,
               games_trained = EXCLUDED.games_trained,
               updated_at = EXCLUDED.updated_at",
        )
        .bind(weights_json)
        .bind(games_trained as i64)
        .bind(history.played_at)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "INSERT INTO games_history
             (played_at, white, black, result, termination, plies, duration_ms, uci_moves, bot_version)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(history.played_at)
        .bind(&history.white)
        .bind(&history.black)
        .bind(&history.result)
        .bind(&history.termination)
        .bind(history.plies)
        .bind(history.duration_ms)
        .bind(&history.uci_moves)
        .bind(&history.bot_version)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    async fn stats_summary(&self) -> Result<EngineSummary> {
        let count_row = sqlx::query("SELECT COUNT(*) as cnt FROM games_history")
            .fetch_one(&self.pool)
            .await?;
        let total_games: i64 = count_row.try_get("cnt")?;
        Ok(EngineSummary {
            unique_positions: 0,
            games_trained: 0,
            total_games_recorded: total_games.max(0) as u64,
        })
    }

    async fn list_recent_games(&self, limit: i64) -> Result<Vec<GameHistoryEntry>> {
        let rows = sqlx::query(
            "SELECT id, played_at, white, black, result, termination, plies, duration_ms, uci_moves, bot_version
             FROM games_history
             ORDER BY id DESC
             LIMIT $1",
        )
        .bind(limit.max(1))
        .fetch_all(&self.pool)
        .await?;

        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(GameHistoryEntry {
                id: r.try_get("id")?,
                played_at: r.try_get("played_at")?,
                white: r.try_get("white")?,
                black: r.try_get("black")?,
                result: r.try_get("result")?,
                termination: r.try_get("termination")?,
                plies: r.try_get("plies")?,
                duration_ms: r.try_get("duration_ms")?,
                uci_moves: r.try_get("uci_moves")?,
                bot_version: r.try_get("bot_version")?,
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::{BotConfig, CapivaraEngine};
    use chess_core::{GameStatus, Side};
    use std::sync::Arc;

    #[tokio::test]
    async fn sqlite_wal_persists_and_reloads_cleanly() {
        let temp_path = std::env::temp_dir().join(format!(
            "capivara_sqlite_test_{}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&temp_path);

        {
            let repo = Arc::new(SqliteRepository::connect(&temp_path).await.unwrap());
            let engine = CapivaraEngine::load(repo, BotConfig::default())
                .await
                .unwrap();

            let moves = vec![
                "f2f3".to_string(),
                "e7e5".to_string(),
                "g2g4".to_string(),
                "d8h4".to_string(),
            ];
            engine
                .learn_from_game(
                    None,
                    &moves,
                    GameStatus::Win(Side::Black),
                    "W",
                    "B",
                    5,
                )
                .await
                .unwrap();
        }

        {
            let repo2 = Arc::new(SqliteRepository::connect(&temp_path).await.unwrap());
            let engine2 = CapivaraEngine::load(repo2, BotConfig::default())
                .await
                .unwrap();
            assert_eq!(engine2.unique_positions(), 4);
            assert_eq!(engine2.games_trained(), 1);
            let sum = engine2.summary().await.unwrap();
            assert_eq!(sum.total_games_recorded, 1);
        }

        let _ = std::fs::remove_file(&temp_path);
        let _ = std::fs::remove_file(temp_path.with_extension("db-wal"));
        let _ = std::fs::remove_file(temp_path.with_extension("db-shm"));
    }
}
