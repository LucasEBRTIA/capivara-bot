use anyhow::{anyhow, Result};
use shakmaty::{fen::Fen, uci::UciMove, Chess};

/// Aplica um lance em notacao UCI (ex: "e2e4", "e7e8q") sobre a posicao atual.
pub fn parse_uci_move(pos: &Chess, uci_str: &str) -> Result<shakmaty::Move> {
    let uci: UciMove = uci_str
        .trim()
        .parse()
        .map_err(|e| anyhow!("UCI invalido '{}': {}", uci_str, e))?;
    uci.to_move(pos)
        .map_err(|e| anyhow!("Lance ilegal '{}': {}", uci_str, e))
}

/// Formata um lance no padrao UCI.
pub fn format_uci_move(mv: &shakmaty::Move) -> String {
    UciMove::from_move(mv, shakmaty::CastlingMode::Standard).to_string()
}

/// Formata uma posicao como string FEN completa.
pub fn format_fen(pos: &Chess) -> String {
    Fen::from_position(pos.clone(), shakmaty::EnPassantMode::Legal).to_string()
}

/// Faz o parse de uma string FEN para `Chess`.
pub fn parse_fen(fen_str: &str) -> Result<Chess> {
    let fen: Fen = fen_str
        .trim()
        .parse()
        .map_err(|e| anyhow!("FEN invalido '{}': {}", fen_str, e))?;
    fen.into_position(shakmaty::CastlingMode::Standard)
        .map_err(|e| anyhow!("Posicao FEN ilegal: {}", e))
}
