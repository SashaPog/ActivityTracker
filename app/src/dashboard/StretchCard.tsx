import type { Stretch, Top } from "../api";
import { formatDuration } from "../format";
import { railQuery } from "./cardQueries";
import { useCard, useDashboardView } from "./DashboardView";
import { clockRange } from "./rail";
import { TopList } from "./TopList";

/** Most names one stretch lists. */
const SHOWN = 8;

/** A stretch's items as a top list, so that the rows look the same. */
function asTop(s: Stretch): Top {
  return {
    range: { from_ms: s.start_ms, to_ms: s.end_ms },
    total: s.items.length,
    entries: s.items.map((i) => ({
      ...i,
      exe_name: null,
      active_ms: i.used_ms,
      passive_ms: 0,
      afk_ms: 0,
    })),
  };
}

/** What the chosen stretch of the rail held. */
export function StretchCard({
  start,
  onClose,
}: {
  start: number;
  onClose: () => void;
}) {
  const { seconds } = useDashboardView();
  const { value } = useCard(railQuery);
  const stretch = value?.stretches.find((s) => s.start_ms === start);
  if (!stretch) return null;
  return (
    <section className="card stretch" aria-label="Stretch">
      <div className="stretch-head">
        <h2>{clockRange(stretch.start_ms, stretch.end_ms)}</h2>
        <span>{formatDuration(stretch.end_ms - stretch.start_ms)}</span>
        <button
          type="button"
          className="control"
          aria-label="Close"
          onClick={onClose}
        >
          ✕
        </button>
      </div>
      <TopList
        top={asTop(stretch)}
        noun="names"
        limit={SHOWN}
        seconds={seconds}
        nowKey={null}
      />
    </section>
  );
}
