import { useCallback } from "react";
import { formatDuration } from "../format";
import { nowText } from "./live";
import { useLiveSelect } from "./useLive";

/**
 * The live "Now" bar (task 3.5.1): what is in front, its state and for how
 * long, and the tentative tail while there is no input ("last 40 s
 * pending · no input"), which turns into AFK at the threshold.
 */
export function NowBar() {
  const t = useLiveSelect(useCallback((s) => nowText(s.live), []));
  if (!t) return null;
  return (
    <section className="now-bar" aria-label="Now" aria-live="off">
      <span className={`now-dot ${t.state}`} />
      <span className="now-label">Now</span>
      <span className="now-name">{t.label}</span>
      {t.site !== null && (
        <>
          <span className="now-sep">·</span>
          <span className="now-site">{t.site}</span>
        </>
      )}
      <span className="now-state">{t.stateLabel}</span>
      <span className="now-duration">
        {formatDuration(t.durationMs, { seconds: true })}
      </span>
      {t.pendingMs !== null && (
        <span
          className="now-pending"
          title="Without input this time turns into AFK at the threshold."
        >
          last {formatDuration(t.pendingMs, { seconds: true })} pending · no
          input
        </span>
      )}
    </section>
  );
}
