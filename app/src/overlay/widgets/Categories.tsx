import type { WidgetPayload } from "../../api";
import { totalParts } from "../appLine";
import { Fit, Head, useSeconds } from "../parts";
import { blockBars, formatClock } from "../view";

/** D: today's top categories. */
export function Categories({ w }: { w: WidgetPayload }) {
  const seconds = useSeconds();
  const rows = w.categories ?? [];
  const bars = blockBars(rows.map((r) => r.ms));
  const empty = !w.label && rows.length === 0 && w.used_ms === null;
  return (
    <div className="ov-panel ov-blocks">
      <Head w={w}>
        {w.session_ms !== null && (
          <span className="ov-clock right">{formatClock(w.session_ms)}</span>
        )}
      </Head>
      {rows.map((r, i) => (
        <div key={r.name} className="ov-block">
          <div className="ov-split">
            <span>{r.name}</span>
            <span className="ov-value">{r.share} %</span>
          </div>
          <div className="ov-track">
            <div
              style={{
                width: `${String(bars[i] ?? 0)}%`,
                background: r.color ?? "var(--track-strong)",
              }}
            />
          </div>
        </div>
      ))}
      {w.used_ms !== null && (
        <div className="ov-line ov-muted">
          <Fit className="" parts={totalParts(w.used_ms, null, seconds)} />
        </div>
      )}
      {empty && <span className="ov-muted">Categories</span>}
    </div>
  );
}
