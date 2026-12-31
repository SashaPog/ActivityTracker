import { use } from "react";
import { formatDuration } from "../../format";
import { useDashboardView } from "../../dashboard/DashboardView";
import { noneWhen } from "../../dashboard/when";
import { Empty } from "../../shell/Empty";
import { NavigateContext } from "../../shell/NavigateContext";
import type { Share } from "./shares";

/** A circle of radius `100 / 2π`: a percent is one unit of its line. */
const RADIUS = 15.9155;

/** The donut, with the largest share named in its middle. */
function Donut({ parts }: { parts: Share[] }) {
  const top = parts.reduce<Share | null>(
    (best, p) => (best === null || p.ms > best.ms ? p : best),
    null,
  );
  return (
    <div className="cats-donut" aria-hidden="true">
      <svg viewBox="0 0 40 40">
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
      {top && (
        <div className="cats-center">
          <b>{top.share} %</b>
          <span>{top.name}</span>
        </div>
      )}
    </div>
  );
}

/** Shares of used time: a donut, and what each color stands for. */
export function ShareCard({ parts }: { parts: Share[] }) {
  const go = use(NavigateContext);
  const { kind, isCurrent } = useDashboardView();
  return (
    <section className="card cats-share" aria-label="Categories">
      <div className="cats-share-head">
        <h2>Categories</h2>
        <button
          type="button"
          className="card-link"
          onClick={() => {
            go("categories");
          }}
        >
          What is inside
        </button>
      </div>
      {parts.length === 0 && (
        <Empty
          title={`Nothing to sort ${noneWhen(kind, isCurrent)}.`}
          hint={
            isCurrent
              ? "Apps and sites go into categories by themselves."
              : undefined
          }
        />
      )}
      {parts.length > 0 && (
        <div className="cats-share-body">
          <Donut parts={parts} />
          <ul className="cats-list">
            {parts.map((p) => (
              <li
                key={p.name}
                className="cats-row"
                title={formatDuration(p.ms)}
              >
                <i className="cats-swatch" style={{ background: p.color }} />
                {p.name === "Other" ? (
                  <button
                    type="button"
                    className="card-link cats-name"
                    onClick={() => {
                      go("categories");
                    }}
                  >
                    Other
                  </button>
                ) : (
                  <span className="cats-name">{p.name}</span>
                )}
                <span>{p.share} %</span>
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}
