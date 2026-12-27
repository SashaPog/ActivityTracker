import type { ReactNode } from "react";
import type { Block, Top } from "../api";
import { formatDuration } from "../format";
import { SiteTile } from "../site/SiteTile";
import { NowPill, nowClass } from "./NowPill";
import { topRows } from "./top";
import { TOP_ROWS } from "./cardQueries";

/** What a block's entries are called. */
export const NOUNS: Record<Block, string> = {
  browser: "sites",
  apps: "apps",
  games: "games",
};

/**
 * A block's top entries with bars scaled to the largest, and "+ N more"
 * (task 4.6). Stored + live time (task 4.10): the site in front ticks;
 * the others stay still. Seconds per the dashboard setting (4.10.1).
 */
export function TopList({
  top,
  noun,
  seconds,
  nowKey,
  games = false,
  limit = TOP_ROWS,
  moreList,
}: {
  limit?: number;
  /** What opens the rest, given how many are left; else they are counted. */
  moreList?: (label: string) => ReactNode;
  top: Top | null;
  noun: string;
  /** Games show the time played, not the time open. */
  games?: boolean;
  seconds: boolean;
  /** The row in front (`TopEntry.id`), highlighted. */
  nowKey: string | null;
}) {
  const { rows, more } = topRows(top, limit);
  if (rows.length === 0) return null;
  return (
    <>
      <ul className="top-list">
        {rows.map((r) => (
          <li key={r.id} className={nowClass(r.id === nowKey)}>
            <div className="top-row">
              <SiteTile tile={r.tile} />
              <span className="top-name" title={r.label}>
                {r.label}
              </span>
              {r.id === nowKey && <NowPill />}
              <span className="top-time">
                {formatDuration(games ? r.activeMs : r.usedMs, { seconds })}
                {games && <small> played</small>}
              </span>
            </div>
            <div className="top-bar">
              <span style={{ width: `${String(r.pct)}%` }} />
            </div>
          </li>
        ))}
      </ul>
      {more > 0 &&
        (moreList?.(`+ ${String(more)} more ${noun}`) ?? (
          <div className="top-more">
            + {more} more {noun}
          </div>
        ))}
    </>
  );
}
