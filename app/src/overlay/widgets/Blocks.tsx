import type { WidgetPayload } from "../../api";
import { formatDuration } from "../../format";
import { totalParts } from "../appLine";
import { Fit, Head, useSeconds } from "../parts";
import { blockBars, formatClock } from "../view";

/** C: Blocks. */
export function Blocks({ w }: { w: WidgetPayload }) {
  const seconds = useSeconds();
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
      <Head w={w}>
        {w.session_ms !== null && (
          <span className="ov-clock right">{formatClock(w.session_ms)}</span>
        )}
      </Head>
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
