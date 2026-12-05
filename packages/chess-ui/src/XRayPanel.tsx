import type { DecisionReport } from "./types";

export interface XRayPanelProps {
  report: DecisionReport | null;
}

export function XRayPanel({ report }: XRayPanelProps) {
  if (!report || report.candidates.length === 0) {
    return (
      <div className="capivara-card">
        <h3 className="capivara-card-title">Raio-X da IA (UCB1 + Camada 2)</h3>
        <p className="capivara-muted">
          Faça um lance ou peça ao bot para jogar para inspecionar as visitas (N),
          taxa média (Q̄), valor PST (L2) e score UCB1.
        </p>
      </div>
    );
  }

  return (
    <div className="capivara-card">
      <div className="capivara-card-header">
        <h3 className="capivara-card-title">Raio-X da IA</h3>
        <span className="capivara-badge">Escolhido: {report.chosen_uci}</span>
      </div>
      <div className="capivara-table-wrap">
        <table className="capivara-table">
          <thead>
            <tr>
              <th>Lance</th>
              <th>N</th>
              <th>Q̄</th>
              <th>L2 (PST)</th>
              <th>UCB1</th>
            </tr>
          </thead>
          <tbody>
            {report.candidates.slice(0, 8).map((c) => {
              const isBest = c.uci === report.chosen_uci;
              return (
                <tr key={c.uci} className={isBest ? "is-best" : ""}>
                  <td className="mono">{c.uci}</td>
                  <td>{c.visits}</td>
                  <td>{c.q_mean.toFixed(3)}</td>
                  <td>{c.l2_value.toFixed(3)}</td>
                  <td>{c.is_unvisited ? "Novo" : c.ucb1_score.toFixed(3)}</td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}
