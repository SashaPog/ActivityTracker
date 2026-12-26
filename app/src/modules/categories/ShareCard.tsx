import { formatDuration } from "../../format";
import type { Share } from "./shares";

/** A circle of radius `100 / 2π`: a percent is one unit of its line. */
const RADIUS = 15.9155;

function Donut({ parts }: { parts: Share[] }) {
  return (
    <svg className="cats-donut" viewBox="0 0 40 40" aria-hidden="true">
      {parts.map((p) => (
        <circle
          key={p.name}
          cx="20"
          cy="20"
          r={RADIUS}
          stroke={p.color}
          strokeDasharray={`${String(p.share)} ${String(100 - p.share)}`}
          // The first arc starts at the top.
          strokeDashoffset={25 - p.from}
        />
      ))}
    </svg>
  );
}

/** Shares of used time: a donut, and what each color stands for. */
export function ShareCard({ title, parts }: { title: string; parts: Share[] }) {
  return (
    <section className="card settings-card cats-share" aria-label={title}>
      <h2>{title}</h2>
      {parts.length === 0 && (
        <p className="settings-note">Nothing in this period.</p>
      )}
      <div className="settings-inline">
        <Donut parts={parts} />
        <ul className="cats-list">
          {parts.map((p) => (
            <li key={p.name} className="cats-row">
              <i className="cats-swatch" style={{ background: p.color }} />
              <span className="cats-name">{p.name}</span>
              <span className="cats-time">{formatDuration(p.ms)}</span>
              <span className="settings-hint">{p.share} %</span>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
