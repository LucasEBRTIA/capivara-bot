use anyhow::Result;
use bot_engine::{
    trainer::{run_benchmark_vs_random, run_self_play_training},
    CapivaraEngine,
};

pub async fn cmd_train(engine: &CapivaraEngine, games: usize, max_plies: usize) -> Result<()> {
    let res = run_self_play_training(engine, games, max_plies).await?;
    println!(
        "Treino concluido: {} partidas em {} ms | Brancas: {} | Pretas: {} | Empates: {} | Posicoes unicas: {}",
        res.games,
        res.elapsed_ms,
        res.white_wins,
        res.black_wins,
        res.draws,
        res.unique_positions_after
    );
    Ok(())
}

pub async fn cmd_bench(engine: &CapivaraEngine, games: usize, max_plies: usize) -> Result<()> {
    let res = run_benchmark_vs_random(engine, games, max_plies).await?;
    println!(
        "Benchmark vs RandomBot: {} partidas em {} ms | Vitorias Capivara: {} | Vitorias Random: {} | Empates: {} | Win-rate decisivo: {:.1}%",
        res.games,
        res.elapsed_ms,
        res.capivara_wins,
        res.random_wins,
        res.draws,
        res.win_rate_pct
    );
    Ok(())
}

pub async fn cmd_stats(engine: &CapivaraEngine) -> Result<()> {
    let s = engine.summary().await?;
    println!(
        "Resumo CapivaraBot: posicoes_unicas={} | partidas_treinadas={} | historico_salvo={}",
        s.unique_positions, s.games_trained, s.total_games_recorded
    );
    Ok(())
}
