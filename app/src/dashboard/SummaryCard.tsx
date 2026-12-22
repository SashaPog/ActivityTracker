import { formatDuration } from "../format";
import { summaryQuery } from "./cardQueries";
import { CardError, useCard, useDashboardView } from "./DashboardView";
import type { ShownSummary } from "./live";
import { StateBar } from "./StateBar";
import { usedParts } from "./summary";

/**
 * Used time (active + passive + AFK), its bar and legend; away and desktop
 * time apart, not counted.
 */
function SummaryView({
  summary,
  label,
  seconds,
}: {
  summary: ShownSummary;
  label: string;
  /** Show seconds (dashboard setting), else minutes. */
  seconds: boolean;
}) {
  // Under a minute every duration shows seconds anyway (SPEC §9.1).
  const unitMs = seconds || summary.used_ms < 60_000 ? 1000 : 60_000;
  const parts = usedParts(summary, {}, unitMs);
  const fmt = (ms: number) => formatDuration(ms, { seconds });
  return (
    <section className="card summary" aria-label="Summary">
      <div className="summary-total">
        <div className="label">{label}</div>
        <div className="big">{fmt(summary.used_ms)}</div>
        <div className="label">Away {fmt(summary.away_ms)}, not counted</div>
        <div
          className="label"
          title="No app in front: desktop, taskbar or a minimized window."
        >
          Desktop {fmt(summary.desktop_ms)}, not counted
        </div>
      </div>
      <div className="summary-states">
        <StateBar parts={parts} />
        <ul className="legend">
          {parts.map((p) => (
            <li key={p.className}>
              <span className="legend-name">
                <span className={`swatch ${p.className}`} />
                {p.label}
              </span>
              <span className="legend-value">
                {fmt(p.shownMs)} <span className="pct">{p.pct}%</span>
              </span>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}

/** The summary card with its own query ("Used today", or "Used" for another range). */
export function SummaryCard() {
  const { isToday, seconds } = useDashboardView();
  const { value, error } = useCard(summaryQuery);
  if (value === null) return <CardError error={error} />;
  return (
    <SummaryView
      summary={value}
      label={isToday ? "Used today" : "Used"}
      seconds={seconds}
    />
  );
}
