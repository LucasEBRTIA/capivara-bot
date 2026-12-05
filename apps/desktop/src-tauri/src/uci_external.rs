use std::process::Stdio;

use anyhow::{anyhow, Result};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

/// Executa um lance usando qualquer engine externa compativel com protocolo UCI
/// (ex: Stockfish), enviando o historico de lances e lendo `bestmove`.
pub async fn query_external_uci_move(
    engine_path: &str,
    uci_moves: &[String],
    movetime_ms: u64,
) -> Result<String> {
    let mut child = Command::new(engine_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| anyhow!("Falha ao iniciar engine UCI '{}': {}", engine_path, e))?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| anyhow!("stdin indisponivel para engine UCI"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow!("stdout indisponivel para engine UCI"))?;
    let mut reader = BufReader::new(stdout).lines();

    stdin.write_all(b"uci\n").await?;
    stdin.flush().await?;
    while let Some(line) = reader.next_line().await? {
        if line.trim() == "uciok" {
            break;
        }
    }

    stdin.write_all(b"isready\n").await?;
    stdin.flush().await?;
    while let Some(line) = reader.next_line().await? {
        if line.trim() == "readyok" {
            break;
        }
    }

    let pos_cmd = if uci_moves.is_empty() {
        "position startpos\n".to_string()
    } else {
        format!("position startpos moves {}\n", uci_moves.join(" "))
    };
    stdin.write_all(pos_cmd.as_bytes()).await?;
    stdin
        .write_all(format!("go movetime {}\n", movetime_ms.max(50)).as_bytes())
        .await?;
    stdin.flush().await?;

    let mut bestmove = None;
    while let Some(line) = reader.next_line().await? {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("bestmove ") {
            if let Some(mv) = rest.split_whitespace().next() {
                bestmove = Some(mv.to_string());
                break;
            }
        }
    }

    let _ = stdin.write_all(b"quit\n").await;
    let _ = stdin.flush().await;
    let _ = child.wait().await;

    bestmove.ok_or_else(|| anyhow!("Engine UCI encerrou sem retornar bestmove"))
}
