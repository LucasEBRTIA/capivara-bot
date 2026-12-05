use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        ConnectInfo, Path, State,
    },
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Extension, Json, Router,
};
use bot_engine::{
    CapivaraEngine, DecisionReport, EngineSummary, GameHistoryEntry, SqliteRepository,
};
use chess_core::{Game, GameStatus, LegalMoveInfo, Side};
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, Mutex};
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use uuid::Uuid;

use crate::anti_abuse::AntiAbuseGuard;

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
pub struct ActiveSessionSummary {
    pub session_id: String,
    pub fen: String,
    pub turn: Side,
    pub plies: usize,
    pub status: String,
    pub human_side: Side,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpeningStat {
    pub first_move: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicStatsResponse {
    pub summary: EngineSummary,
    pub active_games: usize,
    pub weekly_games: usize,
    pub weekly_bot_win_rate_pct: f64,
    pub favorite_openings: Vec<OpeningStat>,
    pub recent_games: Vec<GameHistoryEntry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "payload")]
pub enum SpectatorEvent {
    SessionUpdated(ActiveSessionSummary),
    StatsUpdated {
        unique_positions: u64,
        games_trained: u64,
        active_games: usize,
    },
}

pub struct WebGameSession {
    pub id: String,
    pub human_side: Side,
    pub owner_ip: String,
    pub game: Game,
    pub started_at: Instant,
    pub recorded_learning: bool,
}

#[derive(Clone)]
pub struct ServerState {
    pub engine: Arc<CapivaraEngine>,
    pub sqlite_repo: Option<Arc<SqliteRepository>>,
    pub sessions: Arc<DashMap<String, Arc<Mutex<WebGameSession>>>>,
    pub guard: Arc<AntiAbuseGuard>,
    pub events_tx: broadcast::Sender<SpectatorEvent>,
    pub snapshots_dir: PathBuf,
    pub completed_counter: Arc<AtomicU64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateGameRequest {
    pub human_side: Side,
}

#[derive(Debug, Serialize)]
pub struct CreateGameResponse {
    pub session_id: String,
    pub human_side: Side,
    pub snapshot: GameSnapshot,
    pub report: Option<DecisionReport>,
}

#[derive(Debug, Deserialize)]
pub struct PlayMoveRequest {
    pub uci: String,
}

#[derive(Debug, Serialize)]
pub struct PlayMoveResponse {
    pub session_id: String,
    pub snapshot: GameSnapshot,
    pub report: Option<DecisionReport>,
    pub learning_weight_applied: Option<f64>,
}

pub fn build_router(state: ServerState, static_dir: Option<PathBuf>) -> Router {
    let api = Router::new()
        .route("/api/health", get(health))
        .route("/api/games", post(create_game))
        .route("/api/games/active", get(list_active_games))
        .route("/api/games/{id}", get(get_game))
        .route("/api/games/{id}/move", post(play_move))
        .route("/api/stats", get(get_public_stats))
        .route("/api/ws/spectate", get(ws_spectate))
        .with_state(state)
        .layer(CorsLayer::permissive());

    if let Some(dir) = static_dir {
        if dir.exists() {
            let index = dir.join("index.html");
            let serve = ServeDir::new(dir).not_found_service(ServeFile::new(index));
            return api.fallback_service(serve);
        }
    }

    api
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

fn extract_ip(
    headers: &HeaderMap,
    connect_info: Option<Extension<ConnectInfo<SocketAddr>>>,
) -> String {
    if let Some(forwarded) = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return forwarded.to_string();
    }
    connect_info
        .map(|ci| ci.0 .0.ip().to_string())
        .unwrap_or_else(|| "local".to_string())
}

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({ "ok": true, "service": "capivara-bot-server" }))
}

async fn create_game(
    State(state): State<ServerState>,
    headers: HeaderMap,
    connect_info: Option<Extension<ConnectInfo<SocketAddr>>>,
    Json(req): Json<CreateGameRequest>,
) -> Result<Json<CreateGameResponse>, (StatusCode, String)> {
    let ip = extract_ip(&headers, connect_info);
    if !state.guard.check_rate_limit(&ip) {
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            "Muitas requisicoes deste IP. Aguarde um instante.".to_string(),
        ));
    }

    let id = Uuid::new_v4().to_string();
    let mut game = Game::new();
    let mut report = None;

    if req.human_side == Side::Black {
        let (mv, rep) = state
            .engine
            .choose_move(&game)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        game.play_move(&mv)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        report = Some(rep);
    }

    let snap = snapshot_of(&game);
    let session = Arc::new(Mutex::new(WebGameSession {
        id: id.clone(),
        human_side: req.human_side,
        owner_ip: ip,
        game,
        started_at: Instant::now(),
        recorded_learning: false,
    }));
    state.sessions.insert(id.clone(), session);

    let _ = state.events_tx.send(SpectatorEvent::SessionUpdated(
        ActiveSessionSummary {
            session_id: id.clone(),
            fen: snap.fen.clone(),
            turn: snap.turn,
            plies: snap.plies,
            status: snap.status.clone(),
            human_side: req.human_side,
        },
    ));

    Ok(Json(CreateGameResponse {
        session_id: id,
        human_side: req.human_side,
        snapshot: snap,
        report,
    }))
}

async fn get_game(
    State(state): State<ServerState>,
    Path(id): Path<String>,
) -> Result<Json<GameSnapshot>, (StatusCode, String)> {
    let sess = state
        .sessions
        .get(&id)
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Sessao nao encontrada".to_string()))?;
    let guard = sess.lock().await;
    Ok(Json(snapshot_of(&guard.game)))
}

async fn list_active_games(State(state): State<ServerState>) -> Json<Vec<ActiveSessionSummary>> {
    let mut out = Vec::new();
    for entry in state.sessions.iter() {
        let g = entry.value().lock().await;
        if g.game.status() == GameStatus::Ongoing {
            let snap = snapshot_of(&g.game);
            out.push(ActiveSessionSummary {
                session_id: g.id.clone(),
                fen: snap.fen,
                turn: snap.turn,
                plies: snap.plies,
                status: snap.status,
                human_side: g.human_side,
            });
        }
    }
    Json(out)
}

async fn play_move(
    State(state): State<ServerState>,
    headers: HeaderMap,
    connect_info: Option<Extension<ConnectInfo<SocketAddr>>>,
    Path(id): Path<String>,
    Json(req): Json<PlayMoveRequest>,
) -> Result<Json<PlayMoveResponse>, (StatusCode, String)> {
    let ip = extract_ip(&headers, connect_info);
    if !state.guard.check_rate_limit(&ip) {
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            "Rate limit excedido.".to_string(),
        ));
    }

    let sess_arc = state
        .sessions
        .get(&id)
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Sessao nao encontrada".to_string()))?
        .clone();

    let mut sess = sess_arc.lock().await;
    if sess.game.status() != GameStatus::Ongoing {
        return Err((
            StatusCode::BAD_REQUEST,
            "Partida ja foi encerrada.".to_string(),
        ));
    }
    if sess.game.turn() != sess.human_side {
        return Err((
            StatusCode::BAD_REQUEST,
            "Nao e a vez do jogador humano.".to_string(),
        ));
    }

    // Validacao estrita no servidor contra trapaça ou lances ilegais
    sess.game
        .play_uci(&req.uci)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    let mut report = None;
    if sess.game.status() == GameStatus::Ongoing {
        let (bot_mv, rep) = state
            .engine
            .choose_move(&sess.game)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        sess.game
            .play_move(&bot_mv)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        report = Some(rep);
    }

    let mut learning_weight_applied = None;
    let final_status = sess.game.status();
    if final_status != GameStatus::Ongoing && !sess.recorded_learning {
        sess.recorded_learning = true;
        let weight = state
            .guard
            .register_completed_game_and_weight(&sess.owner_ip, sess.game.plies());
        learning_weight_applied = Some(weight);

        let (white_lbl, black_lbl) = if sess.human_side == Side::White {
            ("WebPlayer", "Capivara")
        } else {
            ("Capivara", "WebPlayer")
        };

        state
            .engine
            .learn_from_game_weighted(
                None,
                sess.game.uci_moves(),
                final_status,
                white_lbl,
                black_lbl,
                sess.started_at.elapsed().as_millis() as u64,
                weight,
            )
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        let count = state.completed_counter.fetch_add(1, Ordering::Relaxed) + 1;
        if count % 50 == 0 {
            if let Some(repo) = state.sqlite_repo.clone() {
                let _ = std::fs::create_dir_all(&state.snapshots_dir);
                let snap_file = state
                    .snapshots_dir
                    .join(format!("capivara_snap_{}.db", count));
                let latest_file = state.snapshots_dir.join("capivara_latest.db");
                tokio::spawn(async move {
                    if repo.create_snapshot(&snap_file).await.is_ok() {
                        let _ = std::fs::copy(&snap_file, &latest_file);
                    }
                });
            }
        }
    }

    let snap = snapshot_of(&sess.game);
    let _ = state.events_tx.send(SpectatorEvent::SessionUpdated(
        ActiveSessionSummary {
            session_id: sess.id.clone(),
            fen: snap.fen.clone(),
            turn: snap.turn,
            plies: snap.plies,
            status: snap.status.clone(),
            human_side: sess.human_side,
        },
    ));

    let _ = state.events_tx.send(SpectatorEvent::StatsUpdated {
        unique_positions: state.engine.unique_positions() as u64,
        games_trained: state.engine.games_trained(),
        active_games: state.sessions.len(),
    });

    Ok(Json(PlayMoveResponse {
        session_id: id,
        snapshot: snap,
        report,
        learning_weight_applied,
    }))
}

async fn get_public_stats(
    State(state): State<ServerState>,
) -> Result<Json<PublicStatsResponse>, (StatusCode, String)> {
    let summary = state
        .engine
        .summary()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let recent_games = state
        .engine
        .recent_games(200)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let week_ago = now_secs - 7 * 86400;

    let mut weekly_games = 0usize;
    let mut bot_wins = 0usize;
    let mut bot_losses = 0usize;
    let mut openings: HashMap<String, usize> = HashMap::new();

    for g in &recent_games {
        if let Some(first_mv) = g.uci_moves.split_whitespace().next() {
            *openings.entry(first_mv.to_string()).or_insert(0) += 1;
        }
        if g.played_at >= week_ago {
            weekly_games += 1;
            let capivara_white = g.white.contains("Capivara");
            let capivara_black = g.black.contains("Capivara");
            match g.result.as_str() {
                "1-0" if capivara_white => bot_wins += 1,
                "1-0" if capivara_black => bot_losses += 1,
                "0-1" if capivara_black => bot_wins += 1,
                "0-1" if capivara_white => bot_losses += 1,
                _ => {}
            }
        }
    }

    let decisive = (bot_wins + bot_losses) as f64;
    let weekly_bot_win_rate_pct = if decisive > 0.0 {
        (bot_wins as f64 / decisive) * 100.0
    } else {
        0.0
    };

    let mut favorite_openings: Vec<OpeningStat> = openings
        .into_iter()
        .map(|(first_move, count)| OpeningStat { first_move, count })
        .collect();
    favorite_openings.sort_by(|a, b| b.count.cmp(&a.count));
    favorite_openings.truncate(5);

    let mut active_games = 0usize;
    for entry in state.sessions.iter() {
        let g = entry.value().lock().await;
        if g.game.status() == GameStatus::Ongoing {
            active_games += 1;
        }
    }

    Ok(Json(PublicStatsResponse {
        summary,
        active_games,
        weekly_games,
        weekly_bot_win_rate_pct,
        favorite_openings,
        recent_games: recent_games.into_iter().take(15).collect(),
    }))
}

async fn ws_spectate(ws: WebSocketUpgrade, State(state): State<ServerState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_spectator_socket(socket, state))
}

async fn handle_spectator_socket(mut socket: WebSocket, state: ServerState) {
    let mut rx = state.events_tx.subscribe();
    while let Ok(ev) = rx.recv().await {
        if let Ok(json) = serde_json::to_string(&ev) {
            if socket.send(Message::Text(json.into())).await.is_err() {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use bot_engine::BotConfig;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn make_test_state() -> (ServerState, PathBuf) {
        let db = std::env::temp_dir().join(format!("capivara_srv_{}.db", Uuid::new_v4()));
        let repo = Arc::new(SqliteRepository::connect(&db).await.unwrap());
        let engine = Arc::new(CapivaraEngine::load(repo.clone(), BotConfig::default()).await.unwrap());
        let (events_tx, _) = broadcast::channel(64);
        let state = ServerState {
            engine,
            sqlite_repo: Some(repo),
            sessions: Arc::new(DashMap::new()),
            guard: Arc::new(AntiAbuseGuard::default()),
            events_tx,
            snapshots_dir: std::env::temp_dir().join("capivara_snaps_test"),
            completed_counter: Arc::new(AtomicU64::new(0)),
        };
        (state, db)
    }

    #[tokio::test]
    async fn server_validates_moves_and_rejects_illegal_ones() {
        let (state, db) = make_test_state().await;
        let app = build_router(state, None);

        // Criar partida como Brancas
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/games")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"human_side":"White"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let created: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let sid = created["session_id"].as_str().unwrap().to_string();

        // Tentar lance ilegal e2e5 -> 400 BAD_REQUEST
        let bad_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/games/{}/move", sid))
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"uci":"e2e5"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_res.status(), StatusCode::BAD_REQUEST);

        // Lance legal e2e4 -> bot responde e plies = 2
        let ok_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/games/{}/move", sid))
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"uci":"e2e4"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok_res.status(), StatusCode::OK);
        let ok_bytes = ok_res.into_body().collect().await.unwrap().to_bytes();
        let played: serde_json::Value = serde_json::from_slice(&ok_bytes).unwrap();
        assert_eq!(played["snapshot"]["plies"].as_u64().unwrap(), 2);

        // /api/stats responde 200
        let stats_res = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/stats")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(stats_res.status(), StatusCode::OK);

        let _ = std::fs::remove_file(&db);
        let _ = std::fs::remove_file(db.with_extension("db-wal"));
        let _ = std::fs::remove_file(db.with_extension("db-shm"));
    }
}
