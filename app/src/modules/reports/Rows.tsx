import type { ReportRow } from "../../api";
import { formatDuration } from "../../format";
import { delta } from "./delta";

/** A card of names with their time and how it changed. */
export function Rows(props: {
  title: string;
  rows: ReportRow[];
  /** The color of a row, where the data has none. */
  color?: (i: number) => string;
}) {
  const { title, rows, color } = props;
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
            <span className="label">{delta(r.ms, r.before_ms)}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
