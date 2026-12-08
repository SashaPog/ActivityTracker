import { useEffect, useState } from "react";
import {
  timeByState,
  timeByTitle,
  type CommandError,
  type SegmentState,
  type StateRow,
  type TitleRow,
} from "./api";
import "./App.css";

const REFRESH_MS = 5000;

const STATE_LABEL: Record<SegmentState, string> = {
  active: "Active",
  passive: "Passive",
  afk: "AFK",
  away: "Away",
};

/** `[local midnight, next local midnight)` for the current day. */
function todayRange(): [number, number] {
  const start = new Date();
  start.setHours(0, 0, 0, 0);
  const end = new Date(start);
  end.setDate(end.getDate() + 1);
  return [start.getTime(), end.getTime()];
}

/** "3 h 20 min", "12 min", "45 s" (SPEC §9.1). */
function formatDuration(ms: number): string {
  const totalS = Math.floor(ms / 1000);
  if (totalS < 60) return `${totalS} s`;
  const h = Math.floor(totalS / 3600);
  const min = Math.floor((totalS % 3600) / 60);
  return h > 0 ? `${h} h ${min} min` : `${min} min`;
}

/** Away segments have no app; a missing app otherwise means the desktop. */
function appLabel(r: TitleRow): string {
  if (r.exe_name !== null) return r.exe_name;
  return r.state === "away" ? "—" : "Desktop";
}

function errorMessage(e: unknown): string {
  if (typeof e === "object" && e !== null && "message" in e) {
    return (e as CommandError).message;
  }
  return String(e);
}

function App() {
  const [rows, setRows] = useState<TitleRow[]>([]);
  const [totals, setTotals] = useState<StateRow[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    const load = async () => {
      try {
        const [from, to] = todayRange();
        const [byTitle, byState] = await Promise.all([
          timeByTitle(from, to),
          timeByState(from, to),
        ]);
        if (!cancelled) {
          setRows(byTitle);
          setTotals(byState);
          setError(null);
        }
      } catch (e) {
        if (!cancelled) setError(errorMessage(e));
      }
    };
    void load();
    const id = setInterval(() => void load(), REFRESH_MS);
    return () => {
      cancelled = true;
      clearInterval(id);
    };
  }, []);

  return (
    <main className="container">
      <h1>Today</h1>
      {error && <p className="error">{error}</p>}
      <ul className="totals">
        {totals.map((t) => (
          <li key={t.state}>
            <span className={`label state-${t.state}`}>
              {STATE_LABEL[t.state]}
            </span>
            <span className="value">{formatDuration(t.duration_ms)}</span>
          </li>
        ))}
      </ul>
      <table>
        <thead>
          <tr>
            <th>App</th>
            <th>Title</th>
            <th className="state">State</th>
            <th className="num">Duration</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => (
            <tr key={`${r.exe_name ?? ""}\u0000${r.title ?? ""}\u0000${r.state}`}>
              <td>{appLabel(r)}</td>
              <td className="title">{r.title ?? "—"}</td>
              <td className={`state-${r.state}`}>{STATE_LABEL[r.state]}</td>
              <td className="num">{formatDuration(r.duration_ms)}</td>
            </tr>
          ))}
          {rows.length === 0 && !error && (
            <tr>
              <td colSpan={4} className="empty">
                Nothing tracked yet today.
              </td>
            </tr>
          )}
        </tbody>
      </table>
    </main>
  );
}

export default App;
