import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  ChessBoardPanel,
  XRayPanel,
  type DecisionReport,
  type EngineSummary,
  type GameHistoryEntry,
  type GameSnapshot,
  type Side,
  type TrainProgress,
} from "@capivara/chess-ui";

type TabMode = "play" | "bot_vs_bot" | "train" | "history";

interface BotMoveResult {
  snapshot: GameSnapshot;
  report: DecisionReport | null;
}

export default function App() {
  const [tab, setTab] = useState<TabMode>("play");
  const [snapshot, setSnapshot] = useState<GameSnapshot | null>(null);
  const [humanSide, setHumanSide] = useState<Side>("White");
  const [orientation, setOrientation] = useState<Side>("White");
  const [showXRay, setShowXRay] = useState<boolean>(true);
  const [exploreMode, setExploreMode] = useState<boolean>(false);
  const [decisionReport, setDecisionReport] = useState<DecisionReport | null>(
    null
  );
  const [summary, setSummary] = useState<EngineSummary>({
    unique_positions: 0,
    games_trained: 0,
    total_games_recorded: 0,
  });
  const [busy, setBusy] = useState(false);

  // Bot vs Bot ao vivo
  const [bvbRunning, setBvbRunning] = useState(false);
  const [bvbSpeedMs, setBvbSpeedMs] = useState(500);
  const [opponentType, setOpponentType] = useState<"self" | "uci">("self");
  const [uciPath, setUciPath] = useState("");
  const bvbTimerRef = useRef<number | null>(null);

  // Treino headless
  const [trainGames, setTrainGames] = useState(200);
  const [trainWorkers, setTrainWorkers] = useState(4);
  const [trainProgress, setTrainProgress] = useState<TrainProgress | null>(
    null
  );
  const [trainingActive, setTrainingActive] = useState(false);

  // Replay / Historico
  const [history, setHistory] = useState<GameHistoryEntry[]>([]);
  const [replayMoves, setReplayMoves] = useState<string[] | null>(null);
  const [replayIndex, setReplayIndex] = useState(0);

  const refreshSummary = useCallback(async () => {
    const s = await invoke<EngineSummary>("get_engine_summary");
    setSummary(s);
  }, []);

  const refreshHistory = useCallback(async () => {
    const list = await invoke<GameHistoryEntry[]>("get_recent_games", {
      limit: 30,
    });
    setHistory(list);
  }, []);

  const startNewGame = useCallback(
    async (side: Side = humanSide) => {
      setBvbRunning(false);
      setReplayMoves(null);
      setDecisionReport(null);
      const snap = await invoke<GameSnapshot>("new_game");
      setSnapshot(snap);
      setOrientation(side);
      if (tab === "play" && side === "Black") {
        setBusy(true);
        try {
          const res = await invoke<BotMoveResult>("bot_play_move", {
            explore: exploreMode,
            labelWhite: "Capivara",
            labelBlack: "Humano",
          });
          setSnapshot(res.snapshot);
          setDecisionReport(res.report);
        } finally {
          setBusy(false);
          await refreshSummary();
        }
      }
    },
    [humanSide, tab, exploreMode, refreshSummary]
  );

  useEffect(() => {
    invoke<GameSnapshot>("get_game_snapshot").then(setSnapshot);
    refreshSummary();
    refreshHistory();

    const unlisten = listen<TrainProgress>("train-progress", (ev) => {
      setTrainProgress(ev.payload);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [refreshSummary, refreshHistory]);

  const handleUserMove = useCallback(
    async (uci: string) => {
      if (!snapshot || busy || snapshot.is_finished) return;
      setBusy(true);
      try {
        const afterUser = await invoke<GameSnapshot>("play_user_move", {
          uci,
          labelWhite: humanSide === "White" ? "Humano" : "Capivara",
          labelBlack: humanSide === "Black" ? "Humano" : "Capivara",
        });
        setSnapshot(afterUser);

        if (!afterUser.is_finished && tab === "play") {
          const res = await invoke<BotMoveResult>("bot_play_move", {
            explore: exploreMode,
            labelWhite: humanSide === "White" ? "Humano" : "Capivara",
            labelBlack: humanSide === "Black" ? "Humano" : "Capivara",
          });
          setSnapshot(res.snapshot);
          setDecisionReport(res.report);
        }
      } finally {
        setBusy(false);
        await refreshSummary();
      }
    },
    [snapshot, busy, humanSide, tab, exploreMode, refreshSummary]
  );

  const handleUndo = useCallback(async () => {
    if (busy) return;
    const snap = await invoke<GameSnapshot>("undo_moves", {
      steps: tab === "play" ? 2 : 1,
    });
    setSnapshot(snap);
    setDecisionReport(null);
  }, [busy, tab]);

  const stepBotVsBot = useCallback(async () => {
    if (!snapshot || snapshot.is_finished || busy) return;
    setBusy(true);
    try {
      const useExternal =
        opponentType === "uci" && snapshot.turn === "Black" && uciPath.trim() !== "";
      const res = useExternal
        ? await invoke<BotMoveResult>("external_uci_play_move", {
            enginePath: uciPath.trim(),
            movetimeMs: 250,
            labelWhite: "Capivara",
            labelBlack: "UCI-Externo",
          })
        : await invoke<BotMoveResult>("bot_play_move", {
            explore: true,
            labelWhite: "Capivara-W",
            labelBlack: "Capivara-B",
          });
      setSnapshot(res.snapshot);
      if (res.report) {
        setDecisionReport(res.report);
      }
      if (res.snapshot.is_finished) {
        setBvbRunning(false);
        await refreshSummary();
        await refreshHistory();
      }
    } finally {
      setBusy(false);
    }
  }, [snapshot, busy, opponentType, uciPath, refreshSummary, refreshHistory]);

  useEffect(() => {
    if (!bvbRunning || tab !== "bot_vs_bot" || !snapshot || snapshot.is_finished) {
      if (bvbTimerRef.current) {
        window.clearTimeout(bvbTimerRef.current);
        bvbTimerRef.current = null;
      }
      return;
    }
    bvbTimerRef.current = window.setTimeout(() => {
      stepBotVsBot();
    }, bvbSpeedMs);
    return () => {
      if (bvbTimerRef.current) {
        window.clearTimeout(bvbTimerRef.current);
      }
    };
  }, [bvbRunning, tab, snapshot, bvbSpeedMs, stepBotVsBot]);

  const startHeadlessTrain = async () => {
    if (trainingActive) return;
    setTrainingActive(true);
    setTrainProgress({
      completed: 0,
      total: trainGames,
      white_wins: 0,
      black_wins: 0,
      draws: 0,
      unique_positions: summary.unique_positions,
    });
    try {
      await invoke("run_headless_training", {
        games: trainGames,
        maxPlies: 200,
        concurrency: trainWorkers,
      });
      await refreshSummary();
      await refreshHistory();
    } finally {
      setTrainingActive(false);
    }
  };

  const openReplay = async (entry: GameHistoryEntry) => {
    const moves = entry.uci_moves
      .split(/\s+/)
      .map((s) => s.trim())
      .filter(Boolean);
    setReplayMoves(moves);
    setReplayIndex(moves.length);
    const snap = await invoke<GameSnapshot>("load_replay_position", {
      uciMoves: moves,
    });
    setSnapshot(snap);
    setDecisionReport(null);
  };

  const stepReplay = async (nextIdx: number) => {
    if (!replayMoves) return;
    const clamped = Math.max(0, Math.min(nextIdx, replayMoves.length));
    setReplayIndex(clamped);
    const snap = await invoke<GameSnapshot>("load_replay_position", {
      uciMoves: replayMoves.slice(0, clamped),
    });
    setSnapshot(snap);
  };

  if (!snapshot) {
    return <div className="app-shell">Carregando Capivara Bot...</div>;
  }

  const interactiveBoard =
    tab === "play" &&
    !replayMoves &&
    !snapshot.is_finished &&
    snapshot.turn === humanSide &&
    !busy;

  return (
    <div className="app-shell">
      <header className="app-header">
        <div className="app-title">
          <h1>Capivara Bot Desktop</h1>
          <div className="tabs">
            <button
              className={`tab-btn ${tab === "play" ? "active" : ""}`}
              onClick={() => {
                setBvbRunning(false);
                setTab("play");
              }}
            >
              Humano vs Bot
            </button>
            <button
              className={`tab-btn ${tab === "bot_vs_bot" ? "active" : ""}`}
              onClick={() => setTab("bot_vs_bot")}
            >
              Bot vs Bot
            </button>
            <button
              className={`tab-btn ${tab === "train" ? "active" : ""}`}
              onClick={() => {
                setBvbRunning(false);
                setTab("train");
              }}
            >
              Treino Headless
            </button>
            <button
              className={`tab-btn ${tab === "history" ? "active" : ""}`}
              onClick={() => {
                setBvbRunning(false);
                refreshHistory();
                setTab("history");
              }}
            >
              Histórico & Replay
            </button>
          </div>
        </div>

        <div className="stats-strip">
          <span>
            Posições: <strong>{summary.unique_positions}</strong>
          </span>
          <span>
            Partidas Treinadas: <strong>{summary.games_trained}</strong>
          </span>
          <span>
            Histórico: <strong>{summary.total_games_recorded}</strong>
          </span>
        </div>
      </header>

      <div className="main-grid">
        <div>
          <ChessBoardPanel
            snapshot={snapshot}
            orientation={orientation}
            interactive={interactiveBoard}
            showXRay={showXRay}
            decisionReport={decisionReport}
            onUserMove={handleUserMove}
          />
        </div>

        <div className="side-panel">
          <div className="status-banner">
            <span>
              Vez: <strong>{snapshot.turn === "White" ? "Brancas" : "Pretas"}</strong>{" "}
              | Lances: <strong>{snapshot.plies}</strong>
              {snapshot.is_check ? " | XEQUE!" : ""}
            </span>
            <span className="capivara-badge">{snapshot.status}</span>
          </div>

          {tab === "play" && (
            <div className="capivara-card">
              <h3 className="capivara-card-title">Controles da Partida</h3>
              <div className="controls-row">
                <button
                  className="capivara-btn capivara-btn-primary"
                  onClick={() => startNewGame(humanSide)}
                >
                  Nova Partida
                </button>
                <button className="capivara-btn" onClick={handleUndo} disabled={busy}>
                  Desfazer
                </button>
                <button
                  className="capivara-btn"
                  onClick={() => {
                    const next: Side = humanSide === "White" ? "Black" : "White";
                    setHumanSide(next);
                    startNewGame(next);
                  }}
                >
                  Jogar de {humanSide === "White" ? "Pretas" : "Brancas"}
                </button>
              </div>
              <div className="controls-row" style={{ marginTop: 10 }}>
                <label style={{ fontSize: "0.84rem", display: "flex", gap: 6 }}>
                  <input
                    type="checkbox"
                    checked={showXRay}
                    onChange={(e) => setShowXRay(e.target.checked)}
                  />
                  Mostrar setas Raio-X
                </label>
                <label style={{ fontSize: "0.84rem", display: "flex", gap: 6 }}>
                  <input
                    type="checkbox"
                    checked={exploreMode}
                    onChange={(e) => setExploreMode(e.target.checked)}
                  />
                  Exploração UCB1 ativa
                </label>
              </div>
            </div>
          )}

          {tab === "bot_vs_bot" && (
            <div className="capivara-card">
              <h3 className="capivara-card-title">Arena Bot vs Bot (Ao Vivo)</h3>
              <div className="controls-row" style={{ marginBottom: 10 }}>
                <div className="field-group">
                  <label>Adversário (Pretas)</label>
                  <select
                    className="field-select"
                    value={opponentType}
                    onChange={(e) =>
                      setOpponentType(e.target.value as "self" | "uci")
                    }
                  >
                    <option value="self">Capivara (Auto-Jogo)</option>
                    <option value="uci">Engine UCI Externa</option>
                  </select>
                </div>
                <div className="field-group">
                  <label>Velocidade</label>
                  <select
                    className="field-select"
                    value={bvbSpeedMs}
                    onChange={(e) => setBvbSpeedMs(Number(e.target.value))}
                  >
                    <option value={1000}>1x (1000ms)</option>
                    <option value={400}>2.5x (400ms)</option>
                    <option value={150}>6x (150ms)</option>
                    <option value={50}>10x (50ms)</option>
                  </select>
                </div>
              </div>

              {opponentType === "uci" && (
                <div className="field-group" style={{ marginBottom: 10 }}>
                  <label>Caminho do executável UCI (ex: stockfish.exe)</label>
                  <input
                    className="field-input"
                    value={uciPath}
                    onChange={(e) => setUciPath(e.target.value)}
                    placeholder="C:\caminho\stockfish.exe"
                  />
                </div>
              )}

              <div className="controls-row">
                <button
                  className="capivara-btn capivara-btn-primary"
                  onClick={() => setBvbRunning((r) => !r)}
                  disabled={snapshot.is_finished}
                >
                  {bvbRunning ? "Pausar" : "Iniciar Ao Vivo"}
                </button>
                <button
                  className="capivara-btn"
                  onClick={stepBotVsBot}
                  disabled={bvbRunning || snapshot.is_finished || busy}
                >
                  Passo (+1 lance)
                </button>
                <button
                  className="capivara-btn"
                  onClick={() => startNewGame("White")}
                >
                  Reiniciar Tabuleiro
                </button>
              </div>
            </div>
          )}

          {tab === "train" && (
            <div className="capivara-card">
              <h3 className="capivara-card-title">Treino Headless em Paralelo</h3>
              <div className="controls-row" style={{ marginBottom: 10 }}>
                <div className="field-group">
                  <label>Partidas</label>
                  <input
                    type="number"
                    className="field-input"
                    value={trainGames}
                    min={10}
                    max={10000}
                    onChange={(e) => setTrainGames(Number(e.target.value))}
                  />
                </div>
                <div className="field-group">
                  <label>Workers (CPU)</label>
                  <input
                    type="number"
                    className="field-input"
                    value={trainWorkers}
                    min={1}
                    max={16}
                    onChange={(e) => setTrainWorkers(Number(e.target.value))}
                  />
                </div>
                <button
                  className="capivara-btn capivara-btn-primary"
                  style={{ alignSelf: "flex-end" }}
                  onClick={startHeadlessTrain}
                  disabled={trainingActive}
                >
                  {trainingActive ? "Treinando..." : "Disparar Treino"}
                </button>
              </div>

              {trainProgress && (
                <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                  <div className="progress-bar-bg">
                    <div
                      className="progress-bar-fill"
                      style={{
                        width: `${Math.round(
                          (trainProgress.completed / Math.max(1, trainProgress.total)) * 100
                        )}%`,
                      }}
                    />
                  </div>
                  <span className="capivara-muted">
                    {trainProgress.completed}/{trainProgress.total} partidas | Brancas:{" "}
                    {trainProgress.white_wins} | Pretas: {trainProgress.black_wins} |
                    Empates: {trainProgress.draws} | Posições:{" "}
                    {trainProgress.unique_positions}
                  </span>
                </div>
              )}
            </div>
          )}

          {tab === "history" && (
            <div className="capivara-card">
              <div className="capivara-card-header">
                <h3 className="capivara-card-title">Partidas Recentes</h3>
                {replayMoves && (
                  <div className="controls-row">
                    <button
                      className="capivara-btn"
                      onClick={() => stepReplay(0)}
                    >
                      |&lt;
                    </button>
                    <button
                      className="capivara-btn"
                      onClick={() => stepReplay(replayIndex - 1)}
                    >
                      &lt;
                    </button>
                    <span className="mono" style={{ fontSize: "0.82rem" }}>
                      {replayIndex}/{replayMoves.length}
                    </span>
                    <button
                      className="capivara-btn"
                      onClick={() => stepReplay(replayIndex + 1)}
                    >
                      &gt;
                    </button>
                    <button
                      className="capivara-btn"
                      onClick={() => stepReplay(replayMoves.length)}
                    >
                      &gt;|
                    </button>
                  </div>
                )}
              </div>

              <div className="history-list">
                {history.length === 0 ? (
                  <p className="capivara-muted">Nenhuma partida registrada ainda.</p>
                ) : (
                  history.map((h) => (
                    <div key={h.id} className="history-item">
                      <span>
                        <strong>#{h.id}</strong> {h.white} vs {h.black} ({h.result}) —{" "}
                        {h.plies} lances
                      </span>
                      <button
                        className="capivara-btn"
                        onClick={() => openReplay(h)}
                      >
                        Replay
                      </button>
                    </div>
                  ))
                )}
              </div>
            </div>
          )}

          <XRayPanel report={decisionReport} />
        </div>
      </div>
    </div>
  );
}
