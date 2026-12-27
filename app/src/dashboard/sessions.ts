import type { GameSession } from "../api";

export type SessionOrder = "date" | "length";

/** The minutes a "hide shorter than" may be set to; 0 hides none. */
export const SHORTEST = [0, 1, 5, 10, 15, 30];
export const SHORTEST_DEFAULT = 10;

const length = (s: GameSession) => s.run.end_ms - s.run.start_ms;

/**
 * The sessions open for at least `minutes`, as they came (by date) or the
 * longest first, and how many are shorter.
 */
export function pickSessions(
  sessions: GameSession[],
  minutes: number,
  order: SessionOrder,
): { shown: GameSession[]; hidden: number } {
  const kept = sessions.filter((s) => length(s) >= minutes * 60_000);
  if (order === "length") kept.sort((a, b) => length(b) - length(a));
  return { shown: kept, hidden: sessions.length - kept.length };
}
