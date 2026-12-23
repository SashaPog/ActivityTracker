import type { WidgetPayload } from "../../api";
import { STATE_LABELS } from "../../format";
import { appLineParts, totalParts } from "../appLine";
import { Fit, Head, useSeconds } from "../parts";
import { formatClock, stateBar } from "../view";

/** The app-today line and the site line under it (both keep their room). */
function AppToday({ line }: { line: WidgetPayload["app_line"] }) {
  const seconds = useSeconds();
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

function Bar({ w }: { w: WidgetPayload }) {
  if (!w.bar) return null;
  return (
    <div className="ov-bar">
      {stateBar(w.bar).map((p) => (
        <div
          key={p.className}
          className={p.className}
          style={{ width: `${String(p.pct)}%` }}
        />
      ))}
    </div>
  );
}

function Total({ w }: { w: WidgetPayload }) {
  const seconds = useSeconds();
  if (w.used_ms === null && w.afk_ms === null) return null;
  return (
    <div className="ov-line ov-total">
      <Fit className="" parts={totalParts(w.used_ms, w.afk_ms, seconds)} />
    </div>
  );
}

/** Nothing of it is on or has anything to show yet. */
function isEmpty(w: WidgetPayload): boolean {
  const nothing = !w.label && w.session_ms === null && !w.bar;
  return nothing && w.used_ms === null && !w.on.includes("app_today");
}

/** B: Card. */
export function Card({ w }: { w: WidgetPayload }) {
  return (
    <div className="ov-panel ov-card">
      <Head w={w}>
        {w.state && <span className="ov-badge">{STATE_LABELS[w.state]}</span>}
      </Head>
      {w.session_ms !== null && (
        <div className="ov-big">{formatClock(w.session_ms)}</div>
      )}
      <Bar w={w} />
      <Total w={w} />
      {w.on.includes("app_today") && <AppToday line={w.app_line} />}
      {isEmpty(w) && <span className="ov-muted">Card</span>}
    </div>
  );
}
