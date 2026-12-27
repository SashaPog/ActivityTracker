import type { Count } from "../api";

/** Counts by hour or by day as upright bars; the ends are named. */
export function ColumnBars({
  counts,
  name,
}: {
  counts: Count[];
  name: string;
}) {
  const most = Math.max(1, ...counts.map((c) => c.count));
  return (
    <div>
      <ul className="columns" aria-label={name}>
        {counts.map((c) => (
          <li
            key={c.label}
            title={`${c.label}: ${String(c.count)}`}
            aria-label={`${c.label}: ${String(c.count)}`}
          >
            <i style={{ height: `${String((c.count * 100) / most)}%` }} />
          </li>
        ))}
      </ul>
      <div className="columns-ends" aria-hidden="true">
        <span>{counts[0]?.label}</span>
        <span>{counts[counts.length - 1]?.label}</span>
      </div>
    </div>
  );
}
