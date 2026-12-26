import type { Count } from "../api";

/** Counts by hour or by day, each with a bar. */
export function CountBars({ counts, name }: { counts: Count[]; name: string }) {
  const most = Math.max(1, ...counts.map((c) => c.count));
  return (
    <ul className="habit-list" aria-label={name}>
      {counts.map((c) => (
        <li key={c.label}>
          <span className="habit-when">{c.label}</span>
          <span className="habit-track">
            <i style={{ width: `${String((c.count * 100) / most)}%` }} />
          </span>
          <span>{c.count}</span>
        </li>
      ))}
    </ul>
  );
}
