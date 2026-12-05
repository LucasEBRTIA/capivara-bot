use std::io::{self, BufRead, Write};

use anyhow::Result;
use bot_engine::CapivaraEngine;
use chess_core::Game;

pub async fn run_uci(engine: &CapivaraEngine) -> Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut game = Game::new();

    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        match tokens[0] {
            "uci" => {
                writeln!(stdout, "id name CapivaraBot 0.1.0")?;
                writeln!(stdout, "id author Capivara Project")?;
                writeln!(stdout, "uciok")?;
                stdout.flush()?;
            }
            "isready" => {
                writeln!(stdout, "readyok")?;
                stdout.flush()?;
            }
            "ucinewgame" => {
                game = Game::new();
            }
            "position" => {
                game = parse_position_command(&tokens[1..])?;
            }
            "go" => {
                match engine.choose_move(&game).await {
                    Ok((_mv, report)) => {
                        if let Some(top) = report.candidates.first() {
                            writeln!(
                                stdout,
                                "info string best={} visits={} q={:.3} l2={:.3} ucb1={:.3}",
                                top.uci, top.visits, top.q_mean, top.l2_value, top.ucb1_score
                            )?;
                        }
                        writeln!(stdout, "bestmove {}", report.chosen_uci)?;
                    }
                    Err(_) => {
                        writeln!(stdout, "bestmove 0000")?;
                    }
                }
                stdout.flush()?;
            }
            "quit" => break,
            _ => {}
        }
    }

    Ok(())
}

pub fn parse_position_command(tokens: &[&str]) -> Result<Game> {
    if tokens.is_empty() {
        return Ok(Game::new());
    }

    let mut idx = 0;
    let mut game = if tokens[0] == "startpos" {
        idx = 1;
        Game::new()
    } else if tokens[0] == "fen" {
        idx = 1;
        let mut fen_parts = Vec::new();
        while idx < tokens.len() && tokens[idx] != "moves" {
            fen_parts.push(tokens[idx]);
            idx += 1;
        }
        Game::from_fen(&fen_parts.join(" "))?
    } else {
        Game::new()
    };

    if idx < tokens.len() && tokens[idx] == "moves" {
        for mv_uci in &tokens[idx + 1..] {
            game.play_uci(mv_uci)?;
        }
    }

    Ok(game)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_startpos_and_moves() {
        let g = parse_position_command(&["startpos", "moves", "e2e4", "e7e5"]).unwrap();
        assert_eq!(g.plies(), 2);
        assert_eq!(g.uci_moves(), &["e2e4", "e7e5"]);
    }
}
