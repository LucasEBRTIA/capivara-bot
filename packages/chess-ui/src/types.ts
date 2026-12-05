export type Side = "White" | "Black";

export interface LegalMoveInfo {
  uci: string;
  from: string;
  to: string;
  resulting_hash: number;
}

export interface GameSnapshot {
  fen: string;
  turn: Side;
  is_check: boolean;
  status: string;
  is_finished: boolean;
  plies: number;
  uci_moves: string[];
  legal_moves: LegalMoveInfo[];
  last_move: [string, string] | null;
}

export interface MoveCandidateEval {
  uci: string;
  from: string;
  to: string;
  resulting_hash: number;
  visits: number;
  q_mean: number;
  l2_value: number;
  ucb1_score: number;
  is_unvisited: boolean;
}

export interface DecisionReport {
  chosen_uci: string;
  candidates: MoveCandidateEval[];
}

export interface EngineSummary {
  unique_positions: number;
  games_trained: number;
  total_games_recorded: number;
}

export interface GameHistoryEntry {
  id: number;
  played_at: number;
  white: string;
  black: string;
  result: string;
  termination: string;
  plies: number;
  duration_ms: number;
  uci_moves: string;
  bot_version: string;
}

export interface TrainProgress {
  completed: number;
  total: number;
  white_wins: number;
  black_wins: number;
  draws: number;
  unique_positions: number;
}
