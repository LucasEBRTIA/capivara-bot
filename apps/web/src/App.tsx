import { useCallback, useEffect, useState } from "react";
import {
  ChessBoardPanel,
  XRayPanel,
  type DecisionReport,
  type EngineSummary,
  type GameHistoryEntry,
  type GameSnapshot,
  type Side,
} from "@capivara/chess-ui";

interface OpeningStat {
  first_move: string;
  count: number;
}

interface PublicStatsResponse {
  summary: EngineSummary;
  active_games: number;
  weekly_games: number;
  weekly_bot_win_rate_pct: number;
  favorite_openings: OpeningStat[];
  recent_games: GameHistoryEntry[];
}

interface ActiveSessionSummary {
  session_id: string;
  fen: string;
  turn: Side;
  plies: number;
  status: string;
  human_side: Side;
}

interface CreateGameResponse {
  session_id: string;
  human_side: Side;
  snapshot: GameSnapshot;
  report: DecisionReport | null;
}

interface PlayMoveResponse {
  session_id: string;
  snapshot: GameSnapshot;
  report: DecisionReport | null;
  learning_weight_applied: number | null;
}

export default function App() {
  const [mode, setMode] = useState<"play" | "spectate">("play");
  const [sessionId, setSessionId] = useState<string | null>(null);
  const [humanSide, setHumanSide] = useState<Side>("White");
  const [snapshot, setSnapshot] = useState<GameSnapshot | null>(null);
  const [report, setReport] = useState<DecisionReport | null>(null);
  const [showXRay, setShowXRay] = useState(true);
  const [busy, setBusy] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [weightNote, setWeightNote] = useState<string | null>(null);

  const [stats, setStats] = useState<PublicStatsResponse | null>(null);
  const [activeSessions, setActiveSessions] = useState<ActiveSessionSummary[]>(
    []
  );
  const [spectatingId, setSpectatingId] = useState<string | null>(null);
  const [spectateSnapshot, setSpectateSnapshot] = useState<GameSnapshot | null>(
    null
  );

  const fetchStats = useCallback(async () => {
    const res = await fetch("/api/stats");
    if (res.ok) {
      setStats(await res.json());
    }
  }, []);

  const fetchActive = useCallback(async () => {
    const res = await fetch("/api/games/active");
    if (res.ok) {
      setActiveSessions(await res.json());
    }
  }, []);

  const startNewGame = useCallback(
    async (side: Side) => {
      setBusy(true);
      setErrorMsg(null);
      setWeightNote(null);
      try {
        const res = await fetch("/api/games", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ human_side: side }),
        });
        if (!res.ok) {
          setErrorMsg(await res.text());
          return;
        }
        const data: CreateGameResponse = await res.json();
        setHumanSide(side);
        setSessionId(data.session_id);
        setSnapshot(data.snapshot);
        setReport(data.report);
        await fetchStats();
      } finally {
        setBusy(false);
      }
    },
    [fetchStats]
  );

  useEffect(() => {
    startNewGame("White");
    fetchActive();

    const proto = window.location.protocol === "https:" ? "wss:" : "ws:";
    const ws = new WebSocket(`${proto}//${window.location.host}/api/ws/spectate`);
    ws.onmessage = (ev) => {
      try {
        const parsed = JSON.parse(ev.data);
        if (parsed.type === "SessionUpdated") {
          fetchActive();
          if (spectatingId && parsed.payload.session_id === spectatingId) {
            fetch(`/api/games/${spectatingId}`)
              .then((r) => (r.ok ? r.json() : null))
              .then((s) => s && setSpectateSnapshot(s));
          }
        } else if (parsed.type === "StatsUpdated") {
          fetchStats();
        }
      } catch {
        // ignore malformed frames
      }
    };
    return () => ws.close();
  }, [startNewGame, fetchActive, fetchStats, spectatingId]);

  const handleUserMove = useCallback(
    async (uci: string) => {
      if (!sessionId || busy || !snapshot || snapshot.is_finished) return;
      setBusy(true);
      setErrorMsg(null);
      try {
        const res = await fetch(`/api/games/${sessionId}/move`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ uci }),
        });
        if (!res.ok) {
          setErrorMsg(await res.text());
          return;
        }
        const data: PlayMoveResponse = await res.json();
        setSnapshot(data.snapshot);
        setReport(data.report);
        if (data.learning_weight_applied !== null) {
          setWeightNote(
            data.learning_weight_applied === 0
              ? "Partida curta ignorada no aprendizado (anti-ruído)."
              : `Aprendizado registrado com peso ${data.learning_weight_applied.toFixed(2)}.`
          );
        }
        await fetchStats();
      } finally {
        setBusy(false);
      }
    },
    [sessionId, busy, snapshot, fetchStats]
  );

  const openSpectate = async (id: string) => {
    setSpectatingId(id);
    const res = await fetch(`/api/games/${id}`);
    if (res.ok) {
      setSpectateSnapshot(await res.json());
    }
  };

  const activeBoardSnapshot =
    mode === "play" ? snapshot : spectateSnapshot ?? snapshot;

  return (
    <div className="web-shell">
      <header className="web-header">
        <div>
          <h1 className="web-title">Capivara Bot — Experimento Vivo</h1>
          <p className="web-subtitle">
            Bot de xadrez que nasceu zerado e aprende em tempo real contra jogadores reais.
          </p>
        </div>
        <div className="row-wrap">
          <button
            className={`capivara-btn ${mode === "play" ? "capivara-btn-primary" : ""}`}
            onClick={() => setMode("play")}
          >
            Jogar Agora
          </button>
          <button
            className={`capivara-btn ${mode === "spectate" ? "capivara-btn-primary" : ""}`}
            onClick={() => {
              fetchActive();
              setMode("spectate");
            }}
          >
            Modo Espectador ({stats?.active_games ?? activeSessions.length})
          </button>
        </div>
      </header>

      <section className="metrics-grid">
        <div className="metric-box">
          <div className="metric-label">Partidas Treinadas</div>
          <div className="metric-value">
            {stats ? stats.summary.games_trained : "—"}
          </div>
        </div>
        <div className="metric-box">
          <div className="metric-label">Posições Únicas</div>
          <div className="metric-value">
            {stats ? stats.summary.unique_positions : "—"}
          </div>
        </div>
        <div className="metric-box">
          <div className="metric-label">Win-Rate (7 dias)</div>
          <div className="metric-value">
            {stats ? `${stats.weekly_bot_win_rate_pct.toFixed(1)}%` : "—"}
          </div>
        </div>
        <div className="metric-box">
          <div className="metric-label">Partidas Ativas</div>
          <div className="metric-value">
            {stats ? stats.active_games : "—"}
          </div>
        </div>
      </section>

      {activeBoardSnapshot && (
        <main className="web-main">
          <div>
            <ChessBoardPanel
              snapshot={activeBoardSnapshot}
              orientation={mode === "play" ? humanSide : "White"}
              interactive={
                mode === "play" &&
                !activeBoardSnapshot.is_finished &&
                activeBoardSnapshot.turn === humanSide &&
                !busy
              }
              showXRay={mode === "play" && showXRay}
              decisionReport={mode === "play" ? report : null}
              onUserMove={handleUserMove}
            />
          </div>

          <div className="web-side">
            <div className="capivara-card">
              <div className="capivara-card-header">
                <h3 className="capivara-card-title">
                  {mode === "play" ? "Sua Partida" : "Transmissão ao Vivo"}
                </h3>
                <span className="capivara-badge">{activeBoardSnapshot.status}</span>
              </div>
              <p className="capivara-muted" style={{ marginBottom: 10 }}>
                Vez: {activeBoardSnapshot.turn === "White" ? "Brancas" : "Pretas"} |{" "}
                Lances: {activeBoardSnapshot.plies}
              </p>

              {mode === "play" && (
                <div className="row-wrap">
                  <button
                    className="capivara-btn capivara-btn-primary"
                    onClick={() => startNewGame(humanSide)}
                    disabled={busy}
                  >
                    Nova Partida
                  </button>
                  <button
                    className="capivara-btn"
                    onClick={() =>
                      startNewGame(humanSide === "White" ? "Black" : "White")
                    }
                    disabled={busy}
                  >
                    Trocar Cor ({humanSide === "White" ? "Pretas" : "Brancas"})
                  </button>
                  <label style={{ fontSize: "0.82rem", display: "flex", gap: 6 }}>
                    <input
                      type="checkbox"
                      checked={showXRay}
                      onChange={(e) => setShowXRay(e.target.checked)}
                    />
                    Raio-X
                  </label>
                </div>
              )}

              {errorMsg && (
                <p style={{ color: "#f87171", fontSize: "0.82rem", marginTop: 8 }}>
                  {errorMsg}
                </p>
              )}
              {weightNote && (
                <p style={{ color: "#34d399", fontSize: "0.82rem", marginTop: 8 }}>
                  {weightNote}
                </p>
              )}
            </div>

            {mode === "spectate" && (
              <div className="capivara-card">
                <h3 className="capivara-card-title">Salas Ativas</h3>
                <div className="list-col">
                  {activeSessions.length === 0 ? (
                    <p className="capivara-muted">
                      Nenhuma partida em andamento agora.
                    </p>
                  ) : (
                    activeSessions.map((s) => (
                      <div key={s.session_id} className="list-item">
                        <span>
                          Sala <span className="mono">{s.session_id.slice(0, 8)}</span>{" "}
                          — {s.plies} lances
                        </span>
                        <button
                          className="capivara-btn"
                          onClick={() => openSpectate(s.session_id)}
                        >
                          Assistir
                        </button>
                      </div>
                    ))
                  )}
                </div>
              </div>
            )}

            {stats && stats.favorite_openings.length > 0 && (
              <div className="capivara-card">
                <h3 className="capivara-card-title">Aberturas Mais Jogadas</h3>
                <div className="row-wrap">
                  {stats.favorite_openings.map((op) => (
                    <span key={op.first_move} className="capivara-badge mono">
                      {op.first_move} ({op.count})
                    </span>
                  ))}
                </div>
              </div>
            )}

            {mode === "play" && <XRayPanel report={report} />}
          </div>
        </main>
      )}
    </div>
  );
}
