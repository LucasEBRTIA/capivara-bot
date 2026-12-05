mod uci_external;

use std::sync::Arc;
use std::time::Instant;

use bot_engine::trainer::{run_parallel_training, TrainResult};
use bot_engine::{
    BotConfig, CapivaraEngine, DecisionReport, EngineSummary, GameHistoryEntry, SqliteRepository,
};
use chess_core::{Game, GameStatus, LegalMoveInfo, Side};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize)]
pub struct GameSnapshot {
    pub fen: String,
    pub turn: Side,
    pub is_check: bool,
    pub status: String,
    pub is_finished: bool,
    pub plies: usize,
    pub uci_moves: Vec<String>,
    pub legal_moves: Vec<LegalMoveInfo>,
    pub last_move: Option<(String, String)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BotMoveResult {
    pub snapshot: GameSnapshot,
    pub report: Option<DecisionReport>,
}

struct ActiveGame {
    game: Game,
    started_at: Instant,
    recorded_learning: bool,
}

impl Default for ActiveGame {
    fn default() -> Self {
        Self {
            game: Game::new(),
            started_at: Instant::now(),
            recorded_learning: false,
        }
    }
}

pub struct AppState {
    engine: Arc<CapivaraEngine>,
    active: Mutex<ActiveGame>,
}

fn snapshot_of(game: &Game) -> GameSnapshot {
    let status = game.status();
    let status_text = match status {
        GameStatus::Ongoing => "Em andamento".to_string(),
        GameStatus::Win(Side::White) => "Vitória das Brancas".to_string(),
        GameStatus::Win(Side::Black) => "Vitória das Pretas".to_string(),
        GameStatus::Draw(reason) => format!("Empate ({:?})", reason),
    };
    let last_move = game.uci_moves().last().and_then(|u| {
        if u.len() >= 4 {
            Some((u[0..2].to_string(), u[2..4].to_string()))
        } else {
            None
        }
    });

    GameSnapshot {
        fen: game.fen(),
        turn: game.turn(),
        is_check: game.is_check(),
        status: status_text,
        is_finished: status != GameStatus::Ongoing,
        plies: game.plies(),
        uci_moves: game.uci_moves().to_vec(),
        legal_moves: game.legal_move_infos(),
        last_move,
    }
}

async fn maybe_record_finished(
    engine: &CapivaraEngine,
    active: &mut ActiveGame,
    label_white: &str,
    label_black: &str,
) -> Result<(), String> {
    let status = active.game.status();
    if status != GameStatus::Ongoing && !active.recorded_learning {
        active.recorded_learning = true;
        engine
            .learn_from_game(
                None,
                active.game.uci_moves(),
                status,
                label_white,
                label_black,
                active.started_at.elapsed().as_millis() as u64,
            )
            .await
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn get_game_snapshot(state: State<'_, AppState>) -> Result<GameSnapshot, String> {
    let active = state.active.lock().await;
    Ok(snapshot_of(&active.game))
}

#[tauri::command]
async fn new_game(state: State<'_, AppState>) -> Result<GameSnapshot, String> {
    let mut active = state.active.lock().await;
    *active = ActiveGame::default();
    Ok(snapshot_of(&active.game))
}

#[tauri::command]
async fn play_user_move(
    state: State<'_, AppState>,
    uci: String,
    label_white: String,
    label_black: String,
) -> Result<GameSnapshot, String> {
    let mut active = state.active.lock().await;
    active.game.play_uci(&uci).map_err(|e| e.to_string())?;
    maybe_record_finished(&state.engine, &mut active, &label_white, &label_black).await?;
    Ok(snapshot_of(&active.game))
}

#[tauri::command]
async fn bot_play_move(
    state: State<'_, AppState>,
    explore: bool,
    label_white: String,
    label_black: String,
) -> Result<BotMoveResult, String> {
    let mut active = state.active.lock().await;
    if active.game.status() != GameStatus::Ongoing {
        return Ok(BotMoveResult {
            snapshot: snapshot_of(&active.game),
            report: None,
        });
    }
    let (mv, report) = state
        .engine
        .choose_move_with_explore(&active.game, explore)
        .await
        .map_err(|e| e.to_string())?;
    active.game.play_move(&mv).map_err(|e| e.to_string())?;
    maybe_record_finished(&state.engine, &mut active, &label_white, &label_black).await?;
    Ok(BotMoveResult {
        snapshot: snapshot_of(&active.game),
        report: Some(report),
    })
}

#[tauri::command]
async fn external_uci_play_move(
    state: State<'_, AppState>,
    engine_path: String,
    movetime_ms: u64,
    label_white: String,
    label_black: String,
) -> Result<BotMoveResult, String> {
    let mut active = state.active.lock().await;
    if active.game.status() != GameStatus::Ongoing {
        return Ok(BotMoveResult {
            snapshot: snapshot_of(&active.game),
            report: None,
        });
    }
    let best =
        uci_external::query_external_uci_move(&engine_path, active.game.uci_moves(), movetime_ms)
            .await
            .map_err(|e| e.to_string())?;
    active.game.play_uci(&best).map_err(|e| e.to_string())?;
    maybe_record_finished(&state.engine, &mut active, &label_white, &label_black).await?;
    Ok(BotMoveResult {
        snapshot: snapshot_of(&active.game),
        report: None,
    })
}

#[tauri::command]
async fn undo_moves(state: State<'_, AppState>, steps: usize) -> Result<GameSnapshot, String> {
    let mut active = state.active.lock().await;
    for _ in 0..steps {
        active.game.undo_last_move().map_err(|e| e.to_string())?;
    }
    active.recorded_learning = false;
    Ok(snapshot_of(&active.game))
}

#[tauri::command]
async fn get_engine_summary(state: State<'_, AppState>) -> Result<EngineSummary, String> {
    state.engine.summary().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_recent_games(
    state: State<'_, AppState>,
    limit: i64,
) -> Result<Vec<GameHistoryEntry>, String> {
    state
        .engine
        .recent_games(limit)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn run_headless_training(
    app: AppHandle,
    state: State<'_, AppState>,
    games: usize,
    max_plies: usize,
    concurrency: usize,
) -> Result<TrainResult, String> {
    let engine = state.engine.clone();
    run_parallel_training(engine, games, max_plies, concurrency, move |progress| {
        let _ = app.emit("train-progress", progress);
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn load_replay_position(uci_moves: Vec<String>) -> Result<GameSnapshot, String> {
    let game = Game::from_uci_moves(&uci_moves).map_err(|e| e.to_string())?;
    Ok(snapshot_of(&game))
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::current_dir().unwrap());
            std::fs::create_dir_all(&data_dir)?;
            let db_path = data_dir.join("capivara_desktop.db");

            let engine = tauri::async_runtime::block_on(async {
                let repo = Arc::new(SqliteRepository::connect(&db_path).await?);
                let eng = CapivaraEngine::load(repo, BotConfig::default()).await?;
                Ok::<Arc<CapivaraEngine>, anyhow::Error>(Arc::new(eng))
            })?;

            app.manage(AppState {
                engine,
                active: Mutex::new(ActiveGame::default()),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_game_snapshot,
            new_game,
            play_user_move,
            bot_play_move,
            external_uci_play_move,
            undo_moves,
            get_engine_summary,
            get_recent_games,
            run_headless_training,
            load_replay_position,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao executar aplicacao Tauri Capivara Bot");
}
