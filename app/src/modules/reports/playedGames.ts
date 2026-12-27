import type { GameSession, ReportRow, ReportSession } from "../../api";

export interface PlayedGame {
  name: string;
  /** The game's time in the week, as its block has it; none past the top. */
  ms: number | null;
  sessions: GameSession[];
}

const asSession = ({ name, start_ms, end_ms, time }: ReportSession) => ({
  run: { name, start_ms, end_ms, color: null },
  active_ms: time.active_ms,
  passive_ms: time.passive_ms,
  afk_ms: time.afk_ms,
});

/** The week's sessions under their games, in the order of the Games block. */
export function byGame(
  sessions: ReportSession[],
  games: ReportRow[],
): PlayedGame[] {
  const found = new Map<string, GameSession[]>();
  for (const s of sessions) {
    const list = found.get(s.name) ?? [];
    list.push(asSession(s));
    found.set(s.name, list);
  }
  const rank = (name: string) => {
    const at = games.findIndex((g) => g.name === name);
    return at < 0 ? games.length : at;
  };
  return [...found]
    .sort(([a], [b]) => rank(a) - rank(b))
    .map(([name, list]) => ({
      name,
      ms: games.find((g) => g.name === name)?.ms ?? null,
      sessions: list,
    }));
}
