import { formatDuration } from "../../format";
import { useDashboardView } from "../../dashboard/DashboardView";
import { noneWhen } from "../../dashboard/when";
import { Empty } from "../../shell/Empty";
import type { Share } from "./shares";

/** Productivity of the used time as one bar, and what its parts are. */
export function ProductivityBar({ parts }: { parts: Share[] }) {
  const { kind, isCurrent } = useDashboardView();
  return (
    <section className="card productivity" aria-label="Productivity">
      <div className="cats-share-head">
        <h2>Productivity</h2>
        <span className="settings-hint">by category and rules</span>
      </div>
      <p className="settings-note">
        Time without a category counts as Neutral.
      </p>
      {parts.length === 0 && (
        <Empty title={`Nothing to weigh ${noneWhen(kind, isCurrent)}.`} />
      )}
      <div className="productivity-bar" aria-hidden="true">
        {parts.map((p) => (
          <i key={p.name} style={{ flexGrow: p.ms, background: p.color }} />
        ))}
      </div>
      <ul className="productivity-legend">
        {parts.map((p) => (
          <li key={p.name}>
            <span className="cats-row">
              <i className="cats-swatch" style={{ background: p.color }} />
              {p.name}
              <span className="settings-hint">{p.share} %</span>
            </span>
            {formatDuration(p.ms)}
          </li>
        ))}
      </ul>
    </section>
  );
}
