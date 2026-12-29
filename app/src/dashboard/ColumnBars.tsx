import type { Count } from "../api";
import { barLabel, everyDay } from "./counts";

/** Counts by hour or by day as upright bars; the ends and middle are named. */
export function ColumnBars({
  counts: given,
  name,
}: {
  counts: Count[];
  name: string;
}) {
  const counts = everyDay(given);
  const ends = [0, Math.floor((counts.length - 1) / 2), counts.length - 1];
  const named = [...new Set(ends)].flatMap((i) => counts[i]?.label ?? []);
  const most = Math.max(1, ...counts.map((c) => c.count));
  return (
    <div className="column-chart">
      <ul className="columns" aria-label={name}>
        {counts.map((c) => (
          <li
            key={c.label}
            title={`${barLabel(c.label)}: ${String(c.count)}`}
            aria-label={`${barLabel(c.label)}: ${String(c.count)}`}
          >
            <i style={{ height: `${String((c.count * 100) / most)}%` }} />
          </li>
        ))}
      </ul>
      <div className="columns-ends" aria-hidden="true">
        {named.map((label) => (
          <span key={label}>{barLabel(label)}</span>
        ))}
      </div>
    </div>
  );
}
