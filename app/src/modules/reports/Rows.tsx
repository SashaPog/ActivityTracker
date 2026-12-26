import type { ReportRow } from "../../api";
import { formatDuration } from "../../format";
import { Change } from "./Change";

/** A card of names with their time and how it changed. */
export function Rows(props: {
  title: string;
  rows: ReportRow[];
  /** The color of a row, where the data has none. */
  color?: (i: number) => string;
  /** A bar under each row, against the longest. */
  bars?: boolean;
}) {
  const { title, rows, color, bars } = props;
  const most = Math.max(1, ...rows.map((r) => r.ms));
  return (
    <section className="card settings-card report-half" aria-label={title}>
      <h2>{title}</h2>
      {rows.length === 0 && <p className="label">Nothing this week.</p>}
      <ul className="report-list">
        {rows.map((r, i) => (
          <li key={r.name}>
            {(r.color ?? color) && (
              <i
                className="report-swatch"
                style={{ background: r.color ?? color?.(i) }}
              />
            )}
            <span className="report-name">{r.name}</span>
            <span>{formatDuration(r.ms)}</span>
            <Change ms={r.ms} before={r.before_ms} />
            {bars && (
              <span className="report-under">
                <i style={{ width: `${String((r.ms * 100) / most)}%` }} />
              </span>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
