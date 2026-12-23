import type { WidgetPayload } from "../../api";
import { formatClock } from "../view";
import { Who, useDur } from "../parts";

/** A: Mini pill. */
export function Pill({ w }: { w: WidgetPayload }) {
  const dur = useDur();
  const empty = !w.label && w.session_ms === null && w.session_afk_ms === null;
  return (
    <div className="ov-panel ov-pill">
      <Who label={w.label} site={w.site} state={w.state} siteOnly />
      {w.session_ms !== null && (
        <span className="ov-clock">{formatClock(w.session_ms)}</span>
      )}
      {w.session_afk_ms !== null && (
        <span className="ov-muted">· AFK {dur(w.session_afk_ms)}</span>
      )}
      {empty && <span className="ov-muted">Mini pill</span>}
    </div>
  );
}
