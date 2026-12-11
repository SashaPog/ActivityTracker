import {
  createContext,
  useContext,
  useEffect,
  useState,
  type CSSProperties,
} from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  onOverlay,
  overlayMoveEnd,
  type FocusState,
  type NowLabel,
  type OverlayPayload,
  type WidgetPayload,
} from "../api";
import { formatDuration } from "../format";
import { type TextPart, appLineParts, totalParts, whoParts } from "./appLine";
import { blockBars, formatClock, stateBar } from "./view";
import { siteTile } from "../site/badge";
import { SiteTile } from "../site/SiteTile";

/** Overlay durations with seconds (task 4.7.2, `show_seconds`). */
const Seconds = createContext(true);

function useDur(): (ms: number) => string {
  const seconds = useContext(Seconds);
  return (ms) => formatDuration(ms, { seconds });
}

const STATE_LABELS: Record<FocusState, string> = {
  active: "Active",
  passive: "Passive",
  afk: "AFK",
  away: "Away",
};

/** Dot + name: the app in front (or alias / Private time / Desktop / Away). */
function Who({
  label,
  site,
  state,
  siteOnly = false,
}: {
  label: NowLabel | null;
  /** The tab's domain with a browser in front (task 4.6.1). */
  site: string | null;
  state: FocusState | null;
  /** The site replaces the browser name (pill, task 4.10.2). */
  siteOnly?: boolean;
}) {
  if (!label) return null;
  return (
    <>
      <span className={`ov-dot ${state ?? "away"}`} />
      <Fit className="ov-name" parts={whoParts(label, site, siteOnly)} />
    </>
  );
}

/**
 * One line of parts that fits its box: the app name shrinks (with "…")
 * first, then the site; times never shrink (task 4.7.1).
 */
export function Fit({
  className,
  parts,
}: {
  className: string;
  parts: TextPart[];
}) {
  return (
    <span className={`ov-fit ${className}`}>
      {parts.map((p, i) =>
        p.fit === "site" ? (
          // The site's badge, in the same color as everywhere (task 4.6.2).
          <span key={i} className="ov-fit-site">
            <SiteTile tile={siteTile(p.text)} small />
            {p.text}
          </span>
        ) : (
          <span key={i} className={`ov-fit-${p.fit}`}>
            {p.text}
          </span>
        ),
      )}
    </span>
  );
}

function Pill({ w }: { w: Extract<WidgetPayload, { id: "pill" }> }) {
  const dur = useDur();
  return (
    <div className="ov-panel ov-pill">
      <Who label={w.label} site={w.site} state={w.state} siteOnly />
      {w.session_ms !== null && (
        <span className="ov-clock">{formatClock(w.session_ms)}</span>
      )}
      {w.afk_ms !== null && (
        <span className="ov-muted">· AFK {dur(w.afk_ms)}</span>
      )}
      {!w.label && w.session_ms === null && w.afk_ms === null && (
        <span className="ov-muted">Mini pill</span>
      )}
    </div>
  );
}

/** The app-today line and the site line under it (both keep their room). */
function AppToday({
  line,
}: {
  line: Extract<WidgetPayload, { id: "card" }>["app_line"];
}) {
  const seconds = useContext(Seconds);
  const t = line ? appLineParts(line, seconds) : null;
  return (
    <>
      <div className="ov-line ov-muted">
        {t && <Fit className="" parts={t.main} />}
      </div>
      <div className="ov-line ov-muted">
        {t?.site && <Fit className="" parts={t.site} />}
      </div>
    </>
  );
}

function Card({ w }: { w: Extract<WidgetPayload, { id: "card" }> }) {
  const seconds = useContext(Seconds);
  const empty =
    !w.label &&
    w.session_ms === null &&
    !w.bar &&
    w.used_ms === null &&
    !w.app_line_on;
  return (
    <div className="ov-panel ov-card">
      {w.label && (
        <div className="ov-head">
          <Who label={w.label} site={w.site} state={w.state} />
          {w.state && <span className="ov-badge">{STATE_LABELS[w.state]}</span>}
        </div>
      )}
      {w.session_ms !== null && (
        <div className="ov-big">{formatClock(w.session_ms)}</div>
      )}
      {w.bar && (
        <div className="ov-bar">
          {stateBar(w.bar).map((p) => (
            <div
              key={p.className}
              className={p.className}
              style={{ width: `${String(p.pct)}%` }}
            />
          ))}
        </div>
      )}
      {(w.used_ms !== null || w.afk_ms !== null) && (
        <div className="ov-line ov-total">
          <Fit className="" parts={totalParts(w.used_ms, w.afk_ms, seconds)} />
        </div>
      )}
      {w.app_line_on && <AppToday line={w.app_line} />}
      {empty && <span className="ov-muted">Card</span>}
    </div>
  );
}

function Blocks({ w }: { w: Extract<WidgetPayload, { id: "blocks" }> }) {
  const seconds = useContext(Seconds);
  const rows: [string, number | null][] = [
    ["Browser", w.browser_ms],
    ["Games", w.games_ms],
    ["Apps", w.apps_ms],
  ];
  const bars = blockBars(rows.map(([, ms]) => ms));
  const empty =
    !w.label && rows.every(([, ms]) => ms === null) && w.used_ms === null;
  return (
    <div className="ov-panel ov-blocks">
      {w.label && (
        <div className="ov-head">
          <Who label={w.label} site={w.site} state={w.state} />
          {w.session_ms !== null && (
            <span className="ov-clock right">{formatClock(w.session_ms)}</span>
          )}
        </div>
      )}
      {rows.map(([name, ms], i) =>
        ms === null ? null : (
          <div key={name} className="ov-block">
            <div className="ov-split">
              <span>{name}</span>
              <span className="ov-value">
                {formatDuration(ms, { seconds })}
              </span>
            </div>
            <div className="ov-track">
              <div style={{ width: `${String(bars[i] ?? 0)}%` }} />
            </div>
          </div>
        ),
      )}
      {w.used_ms !== null && (
        <div className="ov-line ov-muted">
          <Fit className="" parts={totalParts(w.used_ms, null, seconds)} />
        </div>
      )}
      {empty && <span className="ov-muted">Blocks</span>}
    </div>
  );
}

function WidgetView({ w }: { w: WidgetPayload }) {
  switch (w.id) {
    case "pill":
      return <Pill w={w} />;
    case "card":
      return <Card w={w} />;
    case "blocks":
      return <Blocks w={w} />;
  }
}

/**
 * An overlay window (SPEC §9.10): its widgets' panels, stacked toward its
 * corner. Click-through and never focused, except in Move mode, where it
 * can be dragged and ends with Done (or Esc) or Cancel.
 */
export function Overlay() {
  const [p, setP] = useState<OverlayPayload | null>(null);

  useEffect(() => {
    const off = onOverlay(setP);
    return () => {
      void off.then((f) => {
        f();
      });
    };
  }, []);

  const moving = p?.move_mode ?? false;
  useEffect(() => {
    if (!moving) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") void overlayMoveEnd(true);
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
    };
  }, [moving]);

  if (!p) return null;
  const cls = [
    "ov-root",
    p.align_right ? "right" : "left",
    p.align_bottom ? "bottom" : "top",
    moving ? "moving" : "",
  ].join(" ");
  return (
    <div
      className={cls}
      style={{ "--overlay-opacity": p.opacity } as CSSProperties}
      onMouseDown={(e) => {
        if (
          moving &&
          e.button === 0 &&
          !(e.target instanceof HTMLButtonElement)
        ) {
          void getCurrentWindow().startDragging();
        }
      }}
    >
      <Seconds.Provider value={p.show_seconds}>
        <div className="ov-stack">
          {p.widgets.map((w) => (
            <WidgetView key={w.id} w={w} />
          ))}
        </div>
      </Seconds.Provider>
      {moving && (
        <div className="ov-move">
          <span>Drag to move</span>
          <button type="button" onClick={() => void overlayMoveEnd(false)}>
            Cancel
          </button>
          <button
            type="button"
            className="primary"
            onClick={() => void overlayMoveEnd(true)}
          >
            Done
          </button>
        </div>
      )}
    </div>
  );
}
