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
import { icons } from "./icons";
import { MORE_PAUSES, QUICK_PAUSE_MINUTES, statusView } from "./status";
/** How often "N min left" is recomputed during a timed pause. */
const TICK_MS = 10_000;

/**
 * Tracking status and the Pause / Resume button (SPEC §9.1, task 3.7). The
 * pause button is split: a click pauses 15 min, its menu offers the other
 * tray lengths.
 */
export function StatusBox() {
  const [status, setStatus] = useState<TrackingStatus | null>(null);
  const [afk, setAfk] = useState(false);
  const [now, setNow] = useState(() => Date.now());
  const [error, setError] = useState<string | null>(null);
  const [menuOpen, setMenuOpen] = useState(false);
  const boxRef = useRef<HTMLDivElement>(null);

  // Close the menu on a click outside the box or Escape.
  useEffect(() => {
    if (!menuOpen) return;
    const onDown = (e: PointerEvent) => {
      if (!boxRef.current?.contains(e.target as Node)) setMenuOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setMenuOpen(false);
    };
    document.addEventListener("pointerdown", onDown);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("pointerdown", onDown);
      document.removeEventListener("keydown", onKey);
    };
  }, [menuOpen]);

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
        <div className="split-button">
          <button
            type="button"
            className="control split-main"
            onClick={() => {
              run(trackingPause(QUICK_PAUSE_MINUTES));
            }}
          >
            Pause {QUICK_PAUSE_MINUTES} min
          </button>
          <button
            type="button"
            className="control icon split-more"
            aria-label="More pause lengths"
            aria-haspopup="menu"
            aria-expanded={menuOpen}
            onClick={() => {
              setMenuOpen((o) => !o);
            }}
          >
            {icons.more}
          </button>
          {menuOpen && (
            <ul className="menu split-menu" role="menu">
              {MORE_PAUSES.map(({ label, minutes }) => (
                <li key={label} role="none">
                  <button
                    type="button"
                    role="menuitem"
                    onClick={() => {
                      run(trackingPause(minutes));
                    }}
                  >
                    {label}
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
      {error && <div className="status-error">{error}</div>}
    </div>
  );
}
