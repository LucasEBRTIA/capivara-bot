use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{anyhow, Result};
use chess_core::{Game, GameStatus, Move, Side};
use dashmap::DashMap;
use rand::Rng;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::pst::PstModel;
use crate::storage::{BotRepository, EngineSummary, GameHistoryEntry, GameHistoryRecord};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct StateStats {
    pub visits: u64,
    pub reward_sum: f64,
}

impl StateStats {
    pub fn q_mean(&self) -> f64 {
        if self.visits == 0 {
            0.0
        } else {
            self.reward_sum / (self.visits as f64)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoveCandidateEval {
    pub uci: String,
    pub from: String,
    pub to: String,
    pub resulting_hash: u64,
    pub visits: u64,
    pub q_mean: f64,
    pub l2_value: f64,
    pub ucb1_score: f64,
    pub is_unvisited: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionReport {
    pub chosen_uci: String,
    pub candidates: Vec<MoveCandidateEval>,
}

#[derive(Debug, Clone)]
pub struct BotConfig {
    pub ucb_c: f64,
    pub gamma: f64,
    pub pst_lr: f64,
    pub prior_weight: f64,
    pub draw_reward: f64,
    pub repetition_penalty: f64,
    pub bot_version: String,
}

impl Default for BotConfig {
    fn default() -> Self {
        Self {
            ucb_c: 1.414,
            gamma: 0.93,
            pst_lr: 0.015,
            prior_weight: 0.35,
            draw_reward: -0.15,
            repetition_penalty: 0.75,
            bot_version: "0.1.0".to_string(),
        }
    }
}

pub struct CapivaraEngine {
    config: BotConfig,
    stats: DashMap<u64, StateStats>,
    pst: RwLock<PstModel>,
    games_trained: AtomicU64,
    repo: Arc<dyn BotRepository>,
}

impl CapivaraEngine {
    pub async fn load(repo: Arc<dyn BotRepository>, config: BotConfig) -> Result<Self> {
        let loaded_stats = repo.load_all_stats().await?;
        let stats = DashMap::with_capacity(loaded_stats.len().max(1024));
        for (hash, st) in loaded_stats {
            stats.insert(hash, st);
        }

        let (pst_model, games_trained) = match repo.load_pst_model().await? {
            Some(pair) => pair,
            None => (PstModel::new_zeroed(), 0),
        };

        Ok(Self {
            config,
            stats,
            pst: RwLock::new(pst_model),
            games_trained: AtomicU64::new(games_trained),
            repo,
        })
    }

    pub fn unique_positions(&self) -> usize {
        self.stats.len()
    }

    pub fn games_trained(&self) -> u64 {
        self.games_trained.load(Ordering::Relaxed)
    }

    pub async fn summary(&self) -> Result<EngineSummary> {
        let mut s = self.repo.stats_summary().await?;
        s.unique_positions = self.stats.len() as u64;
        s.games_trained = self.games_trained();
        Ok(s)
    }

    pub async fn recent_games(&self, limit: i64) -> Result<Vec<GameHistoryEntry>> {
        self.repo.list_recent_games(limit).await
    }

    /// Seleciona o melhor lance usando Camada 1 (UCB1 sobre memoria Zobrist)
    /// combinada com Camada 2 (prior incremental PST) e retorna relatorio completo (Raio-X).
    pub async fn choose_move(&self, game: &Game) -> Result<(Move, DecisionReport)> {
        self.choose_move_with_explore(game, true).await
    }

    pub async fn choose_move_with_explore(
        &self,
        game: &Game,
        explore: bool,
    ) -> Result<(Move, DecisionReport)> {
        let legal = game.legal_moves();
        if legal.is_empty() {
            return Err(anyhow!("Nao existem lances legais na posicao atual"));
        }

        let mover = game.turn();
        let pst_guard = self.pst.read().await;
        let infos = game.legal_move_infos();

        let mut total_child_visits: u64 = 0;
        let mut raw_entries = Vec::with_capacity(legal.len());

        for (mv, info) in legal.into_iter().zip(infos.into_iter()) {
            let mut next_game = game.clone();
            next_game.play_move(&mv)?;
            let l2 = pst_guard.evaluate(&next_game, mover);
            let st = self
                .stats
                .get(&info.resulting_hash)
                .map(|r| *r.value())
                .unwrap_or_default();
            total_child_visits += st.visits;
            raw_entries.push((mv, info, st, l2));
        }
        drop(pst_guard);

        let ln_parent = ((total_child_visits.max(1)) as f64).ln().max(0.0);
        let history = game.history_hashes();
        let mut rng = rand::thread_rng();

        let mut candidates = Vec::with_capacity(raw_entries.len());
        let mut best_idx = 0usize;
        let mut best_score = f64::NEG_INFINITY;
        let mut any_unvisited = false;

        for (idx, (_mv, info, st, l2)) in raw_entries.iter().enumerate() {
            let is_unvisited = st.visits == 0;
            if is_unvisited {
                any_unvisited = true;
            }
            let rep_count = history.iter().filter(|&&h| h == info.resulting_hash).count();
            let rep_pen = if rep_count > 0 {
                // Penalidade forte para desencorajar ir e voltar pecas repetindo posicoes
                (if is_unvisited { 5_000.0 } else { 0.0 })
                    + self.config.repetition_penalty * (rep_count as f64)
            } else {
                0.0
            };
            let q_mean = st.q_mean();
            let ucb1_score = if is_unvisited {
                if explore {
                    // Garante exploracao de lances ineditos usando Camada 2 + pequeno ruido para desempate
                    10_000.0 + self.config.prior_weight * l2 + rng.gen_range(0.0..1e-4) - rep_pen
                } else {
                    self.config.prior_weight * l2 + rng.gen_range(0.0..1e-4) - rep_pen
                }
            } else {
                let explore_term = if explore {
                    self.config.ucb_c * (ln_parent / (st.visits as f64)).sqrt()
                } else {
                    0.0
                };
                let prior = self.config.prior_weight * (*l2) / (1.0 + st.visits as f64);
                q_mean + explore_term + prior - rep_pen
            };

            if ucb1_score > best_score {
                best_score = ucb1_score;
                best_idx = idx;
            }

            candidates.push(MoveCandidateEval {
                uci: info.uci.clone(),
                from: info.from.clone(),
                to: info.to.clone(),
                resulting_hash: info.resulting_hash,
                visits: st.visits,
                q_mean,
                l2_value: *l2,
                ucb1_score,
                is_unvisited,
            });
        }

        // Ordena candidatos por score decrescente para facilitar leitura no Raio-X / UCI info
        let chosen_uci = candidates[best_idx].uci.clone();
        let chosen_mv = raw_entries.swap_remove(best_idx).0;
        candidates.sort_by(|a, b| {
            b.ucb1_score
                .partial_cmp(&a.ucb1_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let _ = any_unvisited;
        Ok((
            chosen_mv,
            DecisionReport {
                chosen_uci,
                candidates,
            },
        ))
    }

    /// Aplica aprendizado espelhado com desconto temporal (gamma) ao fim de uma partida
    /// e persiste em lote no repositorio (peso padrao = 1.0).
    pub async fn learn_from_game(
        &self,
        initial_fen: Option<&str>,
        uci_moves: &[String],
        status: GameStatus,
        white_name: &str,
        black_name: &str,
        duration_ms: u64,
    ) -> Result<()> {
        self.learn_from_game_weighted(
            initial_fen,
            uci_moves,
            status,
            white_name,
            black_name,
            duration_ms,
            1.0,
        )
        .await
    }

    /// Variante ponderada por `sample_weight` (ex.: 0.0..1.0) para atenuar ruido
    /// em partidas repetidas do mesmo visitante no servidor publico.
    #[allow(clippy::too_many_arguments)]
    pub async fn learn_from_game_weighted(
        &self,
        initial_fen: Option<&str>,
        uci_moves: &[String],
        status: GameStatus,
        white_name: &str,
        black_name: &str,
        duration_ms: u64,
        sample_weight: f64,
    ) -> Result<()> {
        if status == GameStatus::Ongoing || uci_moves.is_empty() {
            return Ok(());
        }

        let weight = sample_weight.clamp(0.0, 1.0);
        let mut replay = match initial_fen {
            Some(fen) => Game::from_fen(fen)?,
            None => Game::new(),
        };

        let mut trajectory: Vec<(u64, Side, Game)> = Vec::with_capacity(uci_moves.len());
        for uci in uci_moves {
            let mover = replay.turn();
            let h = replay.play_uci(uci)?;
            trajectory.push((h, mover, replay.clone()));
        }

        let total_plies = trajectory.len();
        let mut updates: Vec<(u64, StateStats)> = Vec::with_capacity(total_plies);
        let mut pst_guard = self.pst.write().await;

        for (ply_idx, (state_hash, mover, state_game)) in trajectory.iter().enumerate() {
            let base_reward = match status {
                GameStatus::Win(winner) => {
                    if *mover == winner {
                        1.0
                    } else {
                        -1.0
                    }
                }
                GameStatus::Draw(_) => self.config.draw_reward,
                GameStatus::Ongoing => 0.0,
            };

            let steps_from_end = (total_plies - 1 - ply_idx) as i32;
            let discounted_return = base_reward * self.config.gamma.powi(steps_from_end);

            if weight > 0.0 {
                let updated_stat = {
                    let mut entry = self.stats.entry(*state_hash).or_default();
                    entry.visits += 1;
                    entry.reward_sum += discounted_return * weight;
                    *entry.value()
                };
                updates.push((*state_hash, updated_stat));

                pst_guard.update(
                    state_game,
                    *mover,
                    discounted_return,
                    self.config.pst_lr * weight,
                );
            }
        }

        let pst_snapshot = pst_guard.clone();
        drop(pst_guard);

        let games_trained = self.games_trained.fetch_add(1, Ordering::SeqCst) + 1;

        let (result_str, termination_str) = match status {
            GameStatus::Win(Side::White) => ("1-0".to_string(), "checkmate".to_string()),
            GameStatus::Win(Side::Black) => ("0-1".to_string(), "checkmate".to_string()),
            GameStatus::Draw(reason) => ("1/2-1/2".to_string(), format!("{:?}", reason)),
            GameStatus::Ongoing => ("*".to_string(), "ongoing".to_string()),
        };

        let played_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let history = GameHistoryRecord {
            played_at,
            white: white_name.to_string(),
            black: black_name.to_string(),
            result: result_str,
            termination: termination_str,
            plies: total_plies as i64,
            duration_ms: duration_ms as i64,
            uci_moves: uci_moves.join(" "),
            bot_version: self.config.bot_version.clone(),
        };

        self.repo
            .commit_game_learning(&updates, &pst_snapshot, games_trained, &history)
            .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::InMemoryRepository;

    #[tokio::test]
    async fn mirrored_learning_teaches_winning_side_moves() {
        let repo = Arc::new(InMemoryRepository::default());
        let engine = CapivaraEngine::load(repo, BotConfig::default())
            .await
            .unwrap();

        // Mate do louco: Pretas vencem com d8h4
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
                "Capivara",
                "Humano",
                12,
            )
            .await
            .unwrap();

        assert_eq!(engine.unique_positions(), 4);
        assert_eq!(engine.games_trained(), 1);

        // Posicao apos g2g4: hash do estado resultante de d8h4 deve ter reward positivo
        let mut g = Game::new();
        g.play_uci("f2f3").unwrap();
        g.play_uci("e7e5").unwrap();
        g.play_uci("g2g4").unwrap();
        let mut g_win = g.clone();
        let h_win = g_win.play_uci("d8h4").unwrap();

        let st_win = engine.stats.get(&h_win).unwrap();
        assert_eq!(st_win.visits, 1);
        assert!((st_win.q_mean() - 1.0).abs() < 1e-6);
    }

    #[tokio::test]
    async fn ucb1_explores_unvisited_moves_before_repeating_one_win() {
        let repo = Arc::new(InMemoryRepository::default());
        let engine = CapivaraEngine::load(repo, BotConfig::default())
            .await
            .unwrap();

        let mut g = Game::new();
        let h_e2e4 = g.play_uci("e2e4").unwrap();
        engine.stats.insert(
            h_e2e4,
            StateStats {
                visits: 5,
                reward_sum: 5.0,
            },
        );

        let start = Game::new();
        let (_mv, report) = engine.choose_move(&start).await.unwrap();
        // Como existem 19 lances com visits == 0, o UCB1 deve explorar um lance inedito
        assert_ne!(report.chosen_uci, "e2e4");
    }

    #[tokio::test]
    async fn avoids_repeating_positions_in_current_game() {
        let repo = Arc::new(InMemoryRepository::default());
        let engine = CapivaraEngine::load(repo, BotConfig::default())
            .await
            .unwrap();

        let mut g = Game::new();
        g.play_uci("g1f3").unwrap();
        g.play_uci("g8f6").unwrap();
        // Agora f3g1 voltaria exatamente a posicao apos 1...g8f6? Nao, apos 1...g8f6 e vez das Brancas;
        // 2. f3g1 seguido de 2...f6g8 volta ao estado inicial (presente em history_hashes!).
        g.play_uci("f3g1").unwrap();
        // Vez das Pretas: f6g8 voltaria exatamente ao hash inicial
        let (_mv, report) = engine.choose_move(&g).await.unwrap();
        assert_ne!(report.chosen_uci, "f6g8");
    }
}
