import { useEffect, useState } from "react";
import { timeByTitle, type CommandError, type TitleRow } from "./api";
import "./App.css";

const REFRESH_MS = 5000;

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

function errorMessage(e: unknown): string {
  if (typeof e === "object" && e !== null && "message" in e) {
    return (e as CommandError).message;
  }
  return String(e);
}

function App() {
  const [rows, setRows] = useState<TitleRow[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    const load = async () => {
      try {
        const [from, to] = todayRange();
        const data = await timeByTitle(from, to);
        if (!cancelled) {
          setRows(data);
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
      <table>
        <thead>
          <tr>
            <th>App</th>
            <th>Title</th>
            <th className="num">Duration</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => (
            <tr key={`${r.exe_name ?? ""}\u0000${r.title ?? ""}`}>
              <td>{r.exe_name ?? "Desktop"}</td>
              <td className="title">{r.title ?? "—"}</td>
              <td className="num">{formatDuration(r.duration_ms)}</td>
            </tr>
          ))}
          {rows.length === 0 && !error && (
            <tr>
              <td colSpan={3} className="empty">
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
