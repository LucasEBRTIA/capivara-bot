use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use std::time::Instant;

use anyhow::Result;
use chess_core::{DrawReason, Game, GameStatus, Side};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;

use crate::policy::CapivaraEngine;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrainResult {
    pub games: usize,
    pub white_wins: usize,
    pub black_wins: usize,
    pub draws: usize,
    pub unique_positions_after: usize,
    pub elapsed_ms: u128,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub games: usize,
    pub capivara_wins: usize,
    pub random_wins: usize,
    pub draws: usize,
    pub win_rate_pct: f64,
    pub elapsed_ms: u128,
}

/// Executa partidas de auto-treino (Capivara vs Capivara) gravando aprendizado no banco.
pub async fn run_self_play_training(
    engine: &CapivaraEngine,
    games: usize,
    max_plies: usize,
) -> Result<TrainResult> {
    let started = Instant::now();
    let mut res = TrainResult {
        games,
        ..Default::default()
    };

    for _ in 0..games {
        let g_start = Instant::now();
        let mut game = Game::new();

        while game.status() == GameStatus::Ongoing && game.plies() < max_plies {
            let (mv, _) = engine.choose_move(&game).await?;
            game.play_move(&mv)?;
        }

        let final_status = match game.status() {
            GameStatus::Ongoing => GameStatus::Draw(DrawReason::FiftyMoveRule),
            s => s,
        };

        match final_status {
            GameStatus::Win(Side::White) => res.white_wins += 1,
            GameStatus::Win(Side::Black) => res.black_wins += 1,
            GameStatus::Draw(_) => res.draws += 1,
            GameStatus::Ongoing => {}
        }

        engine
            .learn_from_game(
                None,
                game.uci_moves(),
                final_status,
                "Capivara-Self",
                "Capivara-Self",
                g_start.elapsed().as_millis() as u64,
            )
            .await?;
    }

    res.unique_positions_after = engine.unique_positions();
    res.elapsed_ms = started.elapsed().as_millis();
    Ok(res)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainProgress {
    pub completed: usize,
    pub total: usize,
    pub white_wins: usize,
    pub black_wins: usize,
    pub draws: usize,
    pub unique_positions: usize,
}

/// Executa partidas de auto-treino em paralelo usando `concurrency` workers Tokio.
pub async fn run_parallel_training<F>(
    engine: Arc<CapivaraEngine>,
    games: usize,
    max_plies: usize,
    concurrency: usize,
    on_progress: F,
) -> Result<TrainResult>
where
    F: Fn(TrainProgress) + Send + Sync + 'static,
{
    let started = Instant::now();
    let workers = concurrency.max(1).min(games.max(1));
    let sem = Arc::new(Semaphore::new(workers));
    let completed = Arc::new(AtomicUsize::new(0));
    let white_wins = Arc::new(AtomicUsize::new(0));
    let black_wins = Arc::new(AtomicUsize::new(0));
    let draws = Arc::new(AtomicUsize::new(0));
    let cb = Arc::new(on_progress);

    let mut handles = Vec::with_capacity(games);
    for _ in 0..games {
        let permit = sem.clone().acquire_owned().await?;
        let eng = engine.clone();
        let comp = completed.clone();
        let ww = white_wins.clone();
        let bw = black_wins.clone();
        let dw = draws.clone();
        let cb_ref = cb.clone();

        handles.push(tokio::spawn(async move {
            let _permit = permit;
            let g_start = Instant::now();
            let mut game = Game::new();

            while game.status() == GameStatus::Ongoing && game.plies() < max_plies {
                let (mv, _) = eng.choose_move(&game).await?;
                game.play_move(&mv)?;
            }

            let final_status = match game.status() {
                GameStatus::Ongoing => GameStatus::Draw(DrawReason::FiftyMoveRule),
                s => s,
            };

            match final_status {
                GameStatus::Win(Side::White) => {
                    ww.fetch_add(1, Ordering::Relaxed);
                }
                GameStatus::Win(Side::Black) => {
                    bw.fetch_add(1, Ordering::Relaxed);
                }
                GameStatus::Draw(_) => {
                    dw.fetch_add(1, Ordering::Relaxed);
                }
                GameStatus::Ongoing => {}
            }

            eng.learn_from_game(
                None,
                game.uci_moves(),
                final_status,
                "Capivara-Parallel",
                "Capivara-Parallel",
                g_start.elapsed().as_millis() as u64,
            )
            .await?;

            let done = comp.fetch_add(1, Ordering::SeqCst) + 1;
            if done % 10 == 0 || done == games {
                cb_ref(TrainProgress {
                    completed: done,
                    total: games,
                    white_wins: ww.load(Ordering::Relaxed),
                    black_wins: bw.load(Ordering::Relaxed),
                    draws: dw.load(Ordering::Relaxed),
                    unique_positions: eng.unique_positions(),
                });
            }

            Ok::<(), anyhow::Error>(())
        }));
    }

    for h in handles {
        h.await??;
    }

    Ok(TrainResult {
        games,
        white_wins: white_wins.load(Ordering::Relaxed),
        black_wins: black_wins.load(Ordering::Relaxed),
        draws: draws.load(Ordering::Relaxed),
        unique_positions_after: engine.unique_positions(),
        elapsed_ms: started.elapsed().as_millis(),
    })
}

/// Avalia o bot contra um jogador puramente aleatorio (alternando Brancas e Pretas).
pub async fn run_benchmark_vs_random(
    engine: &CapivaraEngine,
    games: usize,
    max_plies: usize,
) -> Result<BenchmarkResult> {
    let started = Instant::now();
    let mut res = BenchmarkResult {
        games,
        ..Default::default()
    };

    for idx in 0..games {
        let capivara_side = if idx % 2 == 0 {
            Side::White
        } else {
            Side::Black
        };
        let mut game = Game::new();

        while game.status() == GameStatus::Ongoing && game.plies() < max_plies {
            let mv = if game.turn() == capivara_side {
                engine.choose_move(&game).await?.0
            } else {
                let legal = game.legal_moves();
                let mut rng = rand::thread_rng();
                legal
                    .choose(&mut rng)
                    .cloned()
                    .expect("ha lances legais quando Ongoing")
            };
            game.play_move(&mv)?;
        }

        match game.status() {
            GameStatus::Win(winner) => {
                if winner == capivara_side {
                    res.capivara_wins += 1;
                } else {
                    res.random_wins += 1;
                }
            }
            GameStatus::Draw(_) | GameStatus::Ongoing => {
                res.draws += 1;
            }
        }
    }

    let decisive = (res.capivara_wins + res.random_wins) as f64;
    res.win_rate_pct = if decisive > 0.0 {
        (res.capivara_wins as f64 / decisive) * 100.0
    } else if res.games > 0 {
        50.0
    } else {
        0.0
    };
    res.elapsed_ms = started.elapsed().as_millis();
    Ok(res)
}
