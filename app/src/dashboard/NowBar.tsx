import { useCallback } from "react";
import { formatDuration } from "../format";
import { nowText } from "./live";
import { useLiveSelect } from "./useLive";
import { icons } from "../shell/icons";

/**
 * The live "Now" bar (task 3.5.1): what is in front, its state and for how
 * long, and on the right what plays in the background (DS.2.2).
 */
export function NowBar() {
  const t = useLiveSelect(useCallback((s) => nowText(s.live), []));
  if (!t) return null;
  return (
    <section className="now-bar" aria-label="Now" aria-live="off">
      <span className="now-front">
        <span className={`now-dot ${t.state}`} />
        <span className="now-label">Now</span>
        <span className="now-name" title={t.label}>
          {t.label}
        </span>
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
      </span>
      {t.playing.length > 0 && (
        <span className="now-playing">
          {t.playing.map((p) => (
            <span
              key={`${String(p.watched)} ${p.name}`}
              title={p.watched ? "On screen" : "Sound only"}
              aria-label={`${p.watched ? "On screen" : "Sound only"} ${p.name}`}
            >
              {p.watched ? icons.watch : icons.listen}
              {p.name}
            </span>
          ))}
        </span>
      )}
    </section>
  );
}
