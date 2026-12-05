use std::time::{Duration, Instant};

use dashmap::DashMap;

/// Protecao contra spam, envenenamento de aberturas e partidas abandonadas.
pub struct AntiAbuseGuard {
    request_windows: DashMap<String, Vec<Instant>>,
    completed_games_by_ip: DashMap<String, Vec<Instant>>,
    pub min_plies_for_learning: usize,
    pub max_requests_per_minute: usize,
}

impl Default for AntiAbuseGuard {
    fn default() -> Self {
        Self {
            request_windows: DashMap::new(),
            completed_games_by_ip: DashMap::new(),
            min_plies_for_learning: 8,
            max_requests_per_minute: 90,
        }
    }
}

impl AntiAbuseGuard {
    pub fn check_rate_limit(&self, ip: &str) -> bool {
        let now = Instant::now();
        let cutoff = now - Duration::from_secs(60);
        let mut entry = self.request_windows.entry(ip.to_string()).or_default();
        entry.retain(|&t| t > cutoff);
        if entry.len() >= self.max_requests_per_minute {
            return false;
        }
        entry.push(now);
        true
    }

    /// Calcula o peso da partida para o aprendizado:
    /// - Ignora partidas com menos de `min_plies_for_learning` (ex.: abandono precoce).
    /// - Atenua progressivamente o peso para multiplas partidas do mesmo IP em 6h.
    pub fn register_completed_game_and_weight(&self, ip: &str, plies: usize) -> f64 {
        if plies < self.min_plies_for_learning {
            return 0.0;
        }
        let now = Instant::now();
        let cutoff = now - Duration::from_secs(6 * 3600);
        let mut entry = self.completed_games_by_ip.entry(ip.to_string()).or_default();
        entry.retain(|&t| t > cutoff);
        let prior_games = entry.len();
        entry.push(now);

        1.0 / (1.0 + 0.5 * (prior_games as f64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_short_games_and_attenuates_repeated_ips() {
        let guard = AntiAbuseGuard::default();

        // Menos de 8 plies -> peso 0.0
        assert_eq!(guard.register_completed_game_and_weight("1.2.3.4", 4), 0.0);

        // 1a partida valida -> 1.0, 2a -> 0.666..., 3a -> 0.5
        let w1 = guard.register_completed_game_and_weight("1.2.3.4", 20);
        let w2 = guard.register_completed_game_and_weight("1.2.3.4", 20);
        let w3 = guard.register_completed_game_and_weight("1.2.3.4", 20);

        assert!((w1 - 1.0).abs() < 1e-6);
        assert!((w2 - (1.0 / 1.5)).abs() < 1e-6);
        assert!((w3 - 0.5).abs() < 1e-6);
    }
}
