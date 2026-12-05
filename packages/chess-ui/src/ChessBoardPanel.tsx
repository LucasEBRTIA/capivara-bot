import { useEffect, useMemo, useRef, useState } from "react";
import { Chessground } from "chessground";
import type { Api } from "chessground/api";
import type { Key } from "chessground/types";
import type { DrawShape } from "chessground/draw";
import type { DecisionReport, GameSnapshot, Side } from "./types";

export interface ChessBoardPanelProps {
  snapshot: GameSnapshot;
  orientation: Side;
  interactive: boolean;
  showXRay: boolean;
  decisionReport: DecisionReport | null;
  onUserMove: (uci: string) => void;
}

export function ChessBoardPanel({
  snapshot,
  orientation,
  interactive,
  showXRay,
  decisionReport,
  onUserMove,
}: ChessBoardPanelProps) {
  const boardRef = useRef<HTMLDivElement | null>(null);
  const cgRef = useRef<Api | null>(null);
  const [pendingPromotion, setPendingPromotion] = useState<{
    from: string;
    to: string;
  } | null>(null);

  const dests = useMemo(() => {
    const map = new Map<Key, Key[]>();
    if (!interactive || snapshot.is_finished) {
      return map;
    }
    for (const m of snapshot.legal_moves) {
      const from = m.from as Key;
      const to = m.to as Key;
      const list = map.get(from) ?? [];
      if (!list.includes(to)) {
        list.push(to);
      }
      map.set(from, list);
    }
    return map;
  }, [snapshot.legal_moves, snapshot.is_finished, interactive]);

  const shapes: DrawShape[] = useMemo(() => {
    if (!showXRay || !decisionReport) return [];
    return decisionReport.candidates.slice(0, 5).map((cand, idx) => {
      const brush =
        cand.uci === decisionReport.chosen_uci
          ? "green"
          : idx <= 1
            ? "blue"
            : "yellow";
      return {
        orig: cand.from as Key,
        dest: cand.to as Key,
        brush,
      };
    });
  }, [showXRay, decisionReport]);

  useEffect(() => {
    if (!boardRef.current) return;
    const api = Chessground(boardRef.current, {
      fen: snapshot.fen,
      orientation: orientation === "White" ? "white" : "black",
      turnColor: snapshot.turn === "White" ? "white" : "black",
      check: snapshot.is_check,
      lastMove: snapshot.last_move
        ? [snapshot.last_move[0] as Key, snapshot.last_move[1] as Key]
        : undefined,
      movable: {
        free: false,
        color:
          interactive && !snapshot.is_finished
            ? snapshot.turn === "White"
              ? "white"
              : "black"
            : undefined,
        dests,
        showDests: true,
      },
      drawable: {
        enabled: true,
        visible: true,
        autoShapes: shapes,
      },
      animation: {
        enabled: true,
        duration: 180,
      },
      events: {
        move: (orig, dest) => {
          const matching = snapshot.legal_moves.filter(
            (m) => m.from === orig && m.to === dest
          );
          if (matching.length === 0) return;
          if (matching.length > 1 || matching[0].uci.length === 5) {
            setPendingPromotion({ from: orig, to: dest });
            return;
          }
          onUserMove(matching[0].uci);
        },
      },
    });
    cgRef.current = api;
    const ro = new ResizeObserver(() => {
      api.redrawAll();
    });
    ro.observe(boardRef.current);
    const raf = requestAnimationFrame(() => api.redrawAll());
    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
      api.destroy();
      cgRef.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    const api = cgRef.current;
    if (!api) return;
    api.set({
      fen: snapshot.fen,
      orientation: orientation === "White" ? "white" : "black",
      turnColor: snapshot.turn === "White" ? "white" : "black",
      check: snapshot.is_check,
      lastMove: snapshot.last_move
        ? [snapshot.last_move[0] as Key, snapshot.last_move[1] as Key]
        : undefined,
      movable: {
        free: false,
        color:
          interactive && !snapshot.is_finished
            ? snapshot.turn === "White"
              ? "white"
              : "black"
            : undefined,
        dests,
        showDests: true,
      },
      drawable: {
        autoShapes: shapes,
      },
      events: {
        move: (orig, dest) => {
          const matching = snapshot.legal_moves.filter(
            (m) => m.from === orig && m.to === dest
          );
          if (matching.length === 0) return;
          if (matching.length > 1 || matching[0].uci.length === 5) {
            setPendingPromotion({ from: orig, to: dest });
            return;
          }
          onUserMove(matching[0].uci);
        },
      },
    });
    requestAnimationFrame(() => api.redrawAll());
  }, [snapshot, orientation, interactive, dests, shapes, onUserMove]);

  return (
    <div className="capivara-board-wrapper">
      <div ref={boardRef} className="capivara-cg-board" />
      {pendingPromotion && (
        <div className="capivara-promo-overlay">
          <div className="capivara-promo-modal">
            <p className="capivara-promo-title">Promover peão para:</p>
            <div className="capivara-promo-buttons">
              {(["q", "r", "b", "n"] as const).map((piece) => {
                const labels: Record<string, string> = {
                  q: "Dama (Q)",
                  r: "Torre (R)",
                  b: "Bispo (B)",
                  n: "Cavalo (N)",
                };
                return (
                  <button
                    key={piece}
                    className="capivara-btn capivara-btn-primary"
                    onClick={() => {
                      const uci = `${pendingPromotion.from}${pendingPromotion.to}${piece}`;
                      setPendingPromotion(null);
                      onUserMove(uci);
                    }}
                  >
                    {labels[piece]}
                  </button>
                );
              })}
              <button
                className="capivara-btn"
                onClick={() => setPendingPromotion(null)}
              >
                Cancelar
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
