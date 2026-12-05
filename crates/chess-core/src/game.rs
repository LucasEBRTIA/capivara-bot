use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use shakmaty::{Board, Chess, Color, Move, Outcome, Position, Role, Square};

use crate::{uci, zobrist};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    White,
    Black,
}

impl From<Color> for Side {
    fn from(c: Color) -> Self {
        match c {
            Color::White => Side::White,
            Color::Black => Side::Black,
        }
    }
}

impl From<Side> for Color {
    fn from(s: Side) -> Self {
        match s {
            Side::White => Color::White,
            Side::Black => Color::Black,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PieceKind {
    Pawn = 0,
    Knight = 1,
    Bishop = 2,
    Rook = 3,
    Queen = 4,
    King = 5,
}

impl From<Role> for PieceKind {
    fn from(role: Role) -> Self {
        match role {
            Role::Pawn => PieceKind::Pawn,
            Role::Knight => PieceKind::Knight,
            Role::Bishop => PieceKind::Bishop,
            Role::Rook => PieceKind::Rook,
            Role::Queen => PieceKind::Queen,
            Role::King => PieceKind::King,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrawReason {
    Stalemate,
    InsufficientMaterial,
    FiftyMoveRule,
    ThreefoldRepetition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameStatus {
    Ongoing,
    Win(Side),
    Draw(DrawReason),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegalMoveInfo {
    pub uci: String,
    pub from: String,
    pub to: String,
    pub resulting_hash: u64,
}

/// Estado completo de uma partida de xadrez com arbitro estrito de regras
/// e rastreamento de repeticao tripla / regra dos 50 lances.
#[derive(Debug, Clone)]
pub struct Game {
    pos: Chess,
    history_hashes: Vec<u64>,
    uci_moves: Vec<String>,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        let pos = Chess::default();
        let h = zobrist::zobrist_hash(&pos);
        Self {
            pos,
            history_hashes: vec![h],
            uci_moves: Vec::new(),
        }
    }

    pub fn from_fen(fen: &str) -> Result<Self> {
        let pos = uci::parse_fen(fen)?;
        let h = zobrist::zobrist_hash(&pos);
        Ok(Self {
            pos,
            history_hashes: vec![h],
            uci_moves: Vec::new(),
        })
    }

    pub fn from_uci_moves(uci_moves: &[String]) -> Result<Self> {
        let mut game = Self::new();
        for mv in uci_moves {
            game.play_uci(mv)?;
        }
        Ok(game)
    }

    pub fn undo_last_move(&mut self) -> Result<bool> {
        if self.uci_moves.is_empty() {
            return Ok(false);
        }
        let len = self.uci_moves.len() - 1;
        let rebuilt = Self::from_uci_moves(&self.uci_moves[..len])?;
        *self = rebuilt;
        Ok(true)
    }

    pub fn position(&self) -> &Chess {
        &self.pos
    }

    pub fn board(&self) -> &Board {
        self.pos.board()
    }

    pub fn turn(&self) -> Side {
        self.pos.turn().into()
    }

    pub fn zobrist_hash(&self) -> u64 {
        *self
            .history_hashes
            .last()
            .expect("history_hashes sempre contem ao menos o estado inicial")
    }

    pub fn fen(&self) -> String {
        uci::format_fen(&self.pos)
    }

    pub fn uci_moves(&self) -> &[String] {
        &self.uci_moves
    }

    pub fn history_hashes(&self) -> &[u64] {
        &self.history_hashes
    }

    pub fn plies(&self) -> usize {
        self.uci_moves.len()
    }

    pub fn is_check(&self) -> bool {
        self.pos.is_check()
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        self.pos.legal_moves().into_iter().collect()
    }

    pub fn legal_move_infos(&self) -> Vec<LegalMoveInfo> {
        self.pos
            .legal_moves()
            .into_iter()
            .map(|mv| {
                let mut next = self.pos.clone();
                next.play_unchecked(&mv);
                let uci_str = uci::format_uci_move(&mv);
                let from = mv.from().map(|s| s.to_string()).unwrap_or_default();
                let to = mv.to().to_string();
                LegalMoveInfo {
                    uci: uci_str,
                    from,
                    to,
                    resulting_hash: zobrist::zobrist_hash(&next),
                }
            })
            .collect()
    }

    pub fn play_move(&mut self, mv: &Move) -> Result<u64> {
        if !self.pos.legal_moves().contains(mv) {
            return Err(anyhow!("Lance ilegal na posicao atual"));
        }
        let uci_str = uci::format_uci_move(mv);
        self.pos.play_unchecked(mv);
        let h = zobrist::zobrist_hash(&self.pos);
        self.history_hashes.push(h);
        self.uci_moves.push(uci_str);
        Ok(h)
    }

    pub fn play_uci(&mut self, uci_str: &str) -> Result<u64> {
        let mv = uci::parse_uci_move(&self.pos, uci_str)?;
        self.play_move(&mv)
    }

    /// Simula o hash Zobrist resultante de um lance sem mutar a partida.
    pub fn peek_hash_after(&self, mv: &Move) -> u64 {
        let mut next = self.pos.clone();
        next.play_unchecked(mv);
        zobrist::zobrist_hash(&next)
    }

    pub fn status(&self) -> GameStatus {
        if let Some(outcome) = self.pos.outcome() {
            return match outcome {
                Outcome::Decisive { winner } => GameStatus::Win(winner.into()),
                Outcome::Draw => {
                    if self.pos.is_stalemate() {
                        GameStatus::Draw(DrawReason::Stalemate)
                    } else {
                        GameStatus::Draw(DrawReason::InsufficientMaterial)
                    }
                }
            };
        }

        if self.pos.halfmoves() >= 100 {
            return GameStatus::Draw(DrawReason::FiftyMoveRule);
        }

        let current = self.zobrist_hash();
        let reps = self.history_hashes.iter().filter(|&&h| h == current).count();
        if reps >= 3 {
            return GameStatus::Draw(DrawReason::ThreefoldRepetition);
        }

        GameStatus::Ongoing
    }

    /// Itera sobre todas as pecas no tabuleiro retornando (cor, tipo, indice 0..63).
    pub fn iter_pieces(&self) -> impl Iterator<Item = (Side, PieceKind, usize)> + '_ {
        self.pos.board().iter().map(|(sq, piece)| {
            (
                Side::from(piece.color),
                PieceKind::from(piece.role),
                usize::from(sq),
            )
        })
    }

    /// Retorna o indice relativo da casa (0..63) na perspectiva da cor informada
    /// (espelhando verticalmente para as Pretas).
    pub fn relative_square(side: Side, square_idx: usize) -> usize {
        let sq = Square::new(square_idx as u32);
        let oriented = match side {
            Side::White => sq,
            Side::Black => sq.flip_vertical(),
        };
        usize::from(oriented)
    }
}

/// Conta o numero de nos folha ate a profundidade `depth` para validacao de regras.
pub fn perft(pos: &Chess, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let moves = pos.legal_moves();
    if depth == 1 {
        return moves.len() as u64;
    }
    let mut nodes = 0u64;
    for mv in moves {
        let mut next = pos.clone();
        next.play_unchecked(&mv);
        nodes += perft(&next, depth - 1);
    }
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perft_startpos() {
        let game = Game::new();
        assert_eq!(perft(game.position(), 1), 20);
        assert_eq!(perft(game.position(), 2), 400);
        assert_eq!(perft(game.position(), 3), 8_902);
        assert_eq!(perft(game.position(), 4), 197_281);
    }

    #[test]
    fn perft_kiwipete() {
        let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        let game = Game::from_fen(fen).unwrap();
        assert_eq!(perft(game.position(), 1), 48);
        assert_eq!(perft(game.position(), 2), 2_039);
        assert_eq!(perft(game.position(), 3), 97_862);
    }

    #[test]
    fn detects_fools_mate_and_black_moves() {
        let mut game = Game::new();
        game.play_uci("f2f3").unwrap();
        assert_eq!(game.turn(), Side::Black);
        game.play_uci("e7e5").unwrap();
        game.play_uci("g2g4").unwrap();
        game.play_uci("d8h4").unwrap();
        assert_eq!(game.status(), GameStatus::Win(Side::Black));
        assert!(game.is_check());
    }

    #[test]
    fn detects_stalemate() {
        let game = Game::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
        assert_eq!(game.status(), GameStatus::Draw(DrawReason::Stalemate));
        assert!(game.legal_moves().is_empty());

        let mut g2 = Game::from_fen("7k/8/6K1/5Q2/8/8/8/8 w - - 0 1").unwrap();
        g2.play_uci("f5f7").unwrap();
        assert_eq!(g2.status(), GameStatus::Draw(DrawReason::Stalemate));
    }

    #[test]
    fn detects_threefold_repetition() {
        let mut game = Game::new();
        for _ in 0..2 {
            game.play_uci("g1f3").unwrap();
            game.play_uci("g8f6").unwrap();
            game.play_uci("f3g1").unwrap();
            game.play_uci("f6g8").unwrap();
        }
        assert_eq!(
            game.status(),
            GameStatus::Draw(DrawReason::ThreefoldRepetition)
        );
    }

    #[test]
    fn detects_fifty_move_rule() {
        let game = Game::from_fen("4k3/8/8/8/8/8/8/4K2R w - - 100 60").unwrap();
        assert_eq!(game.status(), GameStatus::Draw(DrawReason::FiftyMoveRule));
    }

    #[test]
    fn rejects_illegal_moves() {
        let mut game = Game::new();
        assert!(game.play_uci("e2e5").is_err());
        assert!(game.play_uci("e7e5").is_err()); // vez das Brancas
    }
}
