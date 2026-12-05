use shakmaty::{
    zobrist::{Zobrist64, ZobristHash},
    Chess, EnPassantMode,
};

/// Calcula o hash Zobrist de 64 bits de uma posicao considerando apenas
/// casas de en passant efetivamente legais.
pub fn zobrist_hash(pos: &Chess) -> u64 {
    let hash: Zobrist64 = pos.zobrist_hash(EnPassantMode::Legal);
    hash.0
}
