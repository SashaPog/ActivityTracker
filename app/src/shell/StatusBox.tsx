import { useEffect, useState } from "react";
import {
  onLive,
  onTracking,
  toApiError,
  trackingPause,
  trackingResume,
  trackingStatus,
  type TrackingStatus,
} from "../api";
import { statusView } from "./status";

/** The sidebar button pauses for this long; other lengths are in the tray. */
const PAUSE_MINUTES = 15;
/** How often "N min left" is recomputed during a timed pause. */
const TICK_MS = 10_000;

/** Tracking status and the Pause / Resume button (SPEC §9.1, task 3.7). */
export function StatusBox() {
  const [status, setStatus] = useState<TrackingStatus | null>(null);
  const [afk, setAfk] = useState(false);
  const [now, setNow] = useState(() => Date.now());
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    trackingStatus().then(
      (s) => {
        if (!cancelled) setStatus(s);
      },
      (e: unknown) => {
        if (!cancelled) setError(toApiError(e).message);
      },
    );
    const unTracking = onTracking((s) => {
      setStatus(s);
      setNow(Date.now());
    });
    const unLive = onLive((l) => {
      setAfk(l.now?.state === "afk");
    });
    return () => {
      cancelled = true;
      void unTracking.then((un) => {
        un();
      });
      void unLive.then((un) => {
        un();
      });
    };
  }, []);

  const timed = status?.paused === true && status.paused_until_ms !== null;
  useEffect(() => {
    if (!timed) return;
    const id = setInterval(() => {
      setNow(Date.now());
    }, TICK_MS);
    return () => {
      clearInterval(id);
    };
  }, [timed]);

  if (status === null) {
    return error ? <div className="status-box error">{error}</div> : null;
  }
  const view = statusView(status, afk, now);
  const act = () => {
    setError(null);
    const done =
      view.action === "pause" ? trackingPause(PAUSE_MINUTES) : trackingResume();
    done.catch((e: unknown) => {
      setError(toApiError(e).message);
    });
  };
  return (
    <div className="status-box">
      <div className="status-line" role="status">
        <span className={`status-dot ${view.tone}`} aria-hidden="true" />
        {view.label}
      </div>
      <button type="button" className="control" onClick={act}>
        {view.action === "pause" ? `Pause ${PAUSE_MINUTES} min` : "Resume"}
      </button>
      {error && <div className="status-error">{error}</div>}
    </div>
  );
}
