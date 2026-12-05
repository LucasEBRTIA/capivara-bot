use chess_core::{Game, PieceKind, Side};
use serde::{Deserialize, Serialize};

/// Camada 2: Tabela Peca-Casa (Piece-Square Table) inicializada em 0.0.
/// O bot nasce sem conhecimento previo de valor material ou casas fortes,
/// ajustando os pesos via descida de gradiente ao fim de cada partida.
/// Armazenada como vetor linear de 6 * 64 = 384 pesos.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PstModel {
    pub weights: Vec<f64>,
}

impl Default for PstModel {
    fn default() -> Self {
        Self::new_zeroed()
    }
}

impl PstModel {
    pub fn new_zeroed() -> Self {
        Self {
            weights: vec![0.0; 6 * 64],
        }
    }

    #[inline]
    fn idx(kind: PieceKind, rel_sq: usize) -> usize {
        (kind as usize) * 64 + rel_sq
    }

    /// Avalia a posicao na perspectiva de `perspective` em [-1.0, 1.0].
    pub fn evaluate(&self, game: &Game, perspective: Side) -> f64 {
        let mut score = 0.0;
        for (piece_side, kind, sq_idx) in game.iter_pieces() {
            let rel_sq = Game::relative_square(piece_side, sq_idx);
            let w = self.weights[Self::idx(kind, rel_sq)];
            if piece_side == perspective {
                score += w;
            } else {
                score -= w;
            }
        }
        score.tanh()
    }

    /// Atualiza os pesos por descida de gradiente em direcao a `target_return` in [-1.0, 1.0].
    pub fn update(&mut self, game: &Game, perspective: Side, target_return: f64, lr: f64) {
        let pred = self.evaluate(game, perspective);
        let error = target_return - pred;
        let grad_tanh = 1.0 - pred * pred;
        let step = lr * error * grad_tanh;

        if step.abs() < 1e-12 {
            return;
        }

        for (piece_side, kind, sq_idx) in game.iter_pieces() {
            let rel_sq = Game::relative_square(piece_side, sq_idx);
            let sign = if piece_side == perspective { 1.0 } else { -1.0 };
            let entry = &mut self.weights[Self::idx(kind, rel_sq)];
            *entry = (*entry + step * sign).clamp(-5.0, 5.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_zero_and_learns_material_direction() {
        let mut pst = PstModel::new_zeroed();
        let game = Game::from_fen("4k3/8/8/8/8/8/3Q4/4K3 w - - 0 1").unwrap();

        // Inicialmente tudo zerado -> avaliacao exatamente 0.0
        assert!((pst.evaluate(&game, Side::White) - 0.0).abs() < 1e-12);

        // Treina repetidamente que ter Dama vence (+1.0)
        for _ in 0..20 {
            pst.update(&game, Side::White, 1.0, 0.1);
        }
        assert!(pst.evaluate(&game, Side::White) > 0.3);
        assert!(pst.evaluate(&game, Side::Black) < -0.3);
    }
}
