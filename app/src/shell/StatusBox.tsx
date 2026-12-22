import { useEffect, useRef, useState } from "react";
import {
  onLive,
  onTracking,
  toApiError,
  trackingPause,
  trackingResume,
  trackingStatus,
  type TrackingStatus,
} from "../api";
import { PauseMenu } from "./PauseMenu";
import { statusView } from "./status";

/** How often "N min left" is recomputed during a timed pause. */
const TICK_MS = 10_000;

/** What the box shows: the tracking status, AFK from `live`, and the clock. */
function useTrackingStatus() {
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

  return { status, afk, now, error, setError };
}

/** Closes the menu on a click outside `ref` or Escape. */
function useDismiss(
  open: boolean,
  ref: React.RefObject<HTMLElement | null>,
  close: () => void,
) {
  useEffect(() => {
    if (!open) return;
    const onDown = (e: PointerEvent) => {
      if (!ref.current?.contains(e.target as Node)) close();
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") close();
    };
    document.addEventListener("pointerdown", onDown);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("pointerdown", onDown);
      document.removeEventListener("keydown", onKey);
    };
  }, [open, ref, close]);
}

/**
 * Tracking status and the Pause / Resume button (SPEC §9.1, task 3.7). The
 * pause button is split: a click pauses 15 min, its menu offers the other
 * tray lengths.
 */
export function StatusBox() {
  const { status, afk, now, error, setError } = useTrackingStatus();
  const [menuOpen, setMenuOpen] = useState(false);
  const boxRef = useRef<HTMLDivElement>(null);
  useDismiss(menuOpen, boxRef, () => {
    setMenuOpen(false);
  });

  if (status === null) {
    return error ? <div className="status-box error">{error}</div> : null;
  }
  const view = statusView(status, afk, now);
  const run = (done: Promise<void>) => {
    setError(null);
    setMenuOpen(false);
    done.catch((e: unknown) => {
      setError(toApiError(e).message);
    });
  };
  return (
    <div className="status-box" ref={boxRef}>
      <div className="status-line" role="status">
        <span className={`status-dot ${view.tone}`} aria-hidden="true" />
        {view.label}
      </div>
      {view.action === "resume" ? (
        <button
          type="button"
          className="control"
          onClick={() => {
            run(trackingResume());
          }}
        >
          Resume
        </button>
      ) : (
        <PauseMenu
          open={menuOpen}
          onToggle={() => {
            setMenuOpen((o) => !o);
          }}
          onPause={(minutes) => {
            run(trackingPause(minutes));
          }}
        />
      )}
      {error && <div className="status-error">{error}</div>}
    </div>
  );
}
