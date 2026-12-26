import { statsGameSessions, type GameSession } from "../api";
import { formatDuration } from "../format";
import { rangeLabel } from "../range";
import { CardError, useDashboardView } from "./DashboardView";
import { localTime } from "./strip";
import { useRangeQuery } from "./useRangeQuery";
import "./habits.css";

function Row({ session, dated }: { session: GameSession; dated: boolean }) {
  const { run, active_ms, passive_ms, afk_ms } = session;
  const day = new Date(run.start_ms).toLocaleDateString("sv");
  return (
    <li>
      <span className="habit-when">
        {dated && `${rangeLabel(day, "day")}, `}
        {localTime(run.start_ms)}–{localTime(run.end_ms)}
      </span>
      <span className="habit-name">{run.name}</span>
      <span>
        open {formatDuration(run.end_ms - run.start_ms)} · played{" "}
        {formatDuration(active_ms)} · passive {formatDuration(passive_ms)} · AFK{" "}
        {formatDuration(afk_ms)}
      </span>
    </li>
  );
}

/** Each sitting of a game; no card without one. */
export function GameSessionsCard() {
  const { kind } = useDashboardView();
  const { value, error } = useRangeQuery(statsGameSessions);
  if (value === null) return <CardError error={error} />;
  if (value.sessions.length === 0) return null;
  return (
    <section className="card habit" aria-label="Game sessions">
      <h2>Game sessions</h2>
      <ul className="habit-list">
        {value.sessions.map((s) => (
          <Row
            key={`${s.run.name} ${String(s.run.start_ms)}`}
            session={s}
            dated={kind !== "day"}
          />
        ))}
      </ul>
    </section>
  );
}
