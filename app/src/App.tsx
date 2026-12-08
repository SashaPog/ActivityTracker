import { useEffect, useState } from "react";
import {
  statsCurrentDay,
  statsSummary,
  statsTop,
  toApiError,
  type Summary,
  type TopEntry,
  type TopKey,
} from "./api";
import { formatDuration } from "./format";
import "./App.css";

const REFRESH_MS = 5000;
const TOP_LIMIT = 20;

/** Interim view of today (task 3.3); the Compact dashboard replaces it in 3.4. */
const TOTALS: {
  key: Exclude<keyof Summary, "range">;
  label: string;
  className: string;
}[] = [
  { key: "used_ms", label: "Used", className: "" },
  { key: "active_ms", label: "Active", className: "state-active" },
  { key: "passive_ms", label: "Passive", className: "state-passive" },
  { key: "afk_ms", label: "AFK", className: "state-afk" },
  { key: "away_ms", label: "Away", className: "state-away" },
];

function entryLabel(e: TopEntry): string {
  switch (e.key.type) {
    case "private":
      return "Private time";
    case "desktop":
      return "Desktop";
    default:
      return e.name ?? e.exe_name ?? "—";
  }
}

function keyId(k: TopKey): string {
  return k.type === "app" || k.type === "alias" ? `${k.type}:${k.id}` : k.type;
}

function App() {
  const [summary, setSummary] = useState<Summary | null>(null);
  const [top, setTop] = useState<TopEntry[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    const load = async () => {
      try {
        const day = await statsCurrentDay();
        const range = { kind: "day", day } as const;
        const [s, t] = await Promise.all([
          statsSummary(range),
          statsTop(range, "apps", TOP_LIMIT),
        ]);
        if (!cancelled) {
          setSummary(s);
          setTop(t.entries);
          setError(null);
        }
      } catch (e) {
        if (!cancelled) setError(toApiError(e).message);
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
      {summary && (
        <ul className="totals">
          {TOTALS.map((t) => (
            <li key={t.key}>
              <span className={`label ${t.className}`}>{t.label}</span>
              <span className="value">{formatDuration(summary[t.key])}</span>
            </li>
          ))}
        </ul>
      )}
      <h2>Apps</h2>
      <table>
        <thead>
          <tr>
            <th>App</th>
            <th className="num">Used</th>
            <th className="num">Active</th>
            <th className="num">Open</th>
          </tr>
        </thead>
        <tbody>
          {top.map((e) => (
            <tr key={keyId(e.key)}>
              <td>{entryLabel(e)}</td>
              <td className="num">{formatDuration(e.used_ms)}</td>
              <td className="num">{formatDuration(e.active_ms)}</td>
              <td className="num">{formatDuration(e.open_ms)}</td>
            </tr>
          ))}
          {top.length === 0 && !error && (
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
