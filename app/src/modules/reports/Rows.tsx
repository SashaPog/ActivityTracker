import { drawn } from "../../site/color";
import type { ReportRow } from "../../api";
import { formatDuration } from "../../format";
import { Change } from "./Change";

/** A pane of names with their time and how it changed, one line each. */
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
      <ul className="report-rows">
        {rows.map((r, i) => (
          <li key={r.name}>
            <i
              className="report-swatch"
              style={{
                background: color && !r.color ? color(i) : drawn(r.color),
              }}
            />
            <span className="report-name">{r.name}</span>
            <span>{formatDuration(r.ms)}</span>
            <Change ms={r.ms} before={r.before_ms} />
          </li>
        ))}
      </ul>
    </section>
  );
}
