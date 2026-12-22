import { useMemo, useState, type ReactNode } from "react";
import {
  statsBlockDetail,
  type Block,
  type Detail,
  type TopEntry,
} from "../api";
import { formatDuration } from "../format";
import { icons } from "../shell/icons";
import { DETAIL_PAGE, detailRows, expandable } from "./detail";
import { CardError, useCard, useDashboardView } from "./DashboardView";
import { detailWithLive } from "./live";
import { NowPill, nowClass } from "./NowPill";
import { ShowMore } from "./ShowMore";
import type { CardQuery } from "./useCardStats";

/** A duration, with seconds when the dashboard setting is on (4.10.1). */
const fmt = (ms: number, seconds: boolean) => formatDuration(ms, { seconds });

/** What the top entry holds, `limit` rows: a site's pages (with live time) or an app's titles. */
function childrenQuery(
  block: Block,
  entry: TopEntry,
  limit: number,
): CardQuery<Detail, Detail> {
  return {
    fetch: (range, until) =>
      statsBlockDetail({
        range,
        until_ms: until,
        block,
        key: entry.key,
        limit,
      }),
    rangeTo: (d) => d.range.to_ms,
    // Only a site's pages have live time (by URL).
    combine: (d, live) =>
      entry.key.type === "site" ? detailWithLive(d, live).detail : d,
  };
}

/** One top entry; expandable ones open to their children. */
export function DetailedRow(props: {
  block: Block;
  entry: TopEntry;
  label: string;
  tile: ReactNode;
  pct: number;
  /**
   * Set when this row is the one in front: the page in front below it (or
   * `null`); `undefined` for other rows.
   */
  nowPage: string | null | undefined;
}) {
  const { block, entry, label, tile, pct, nowPage } = props;
  const { seconds } = useDashboardView();
  const [open, setOpen] = useState(false);
  const isNow = nowPage !== undefined;
  const canOpen = block !== "games" && expandable(entry.key);
  const noun = entry.key.type === "site" ? "pages" : "window titles";
  return (
    <li>
      <div className={isNow ? "row-box now" : "row-box"}>
        <div className="top-row">
          {canOpen ? (
            <button
              type="button"
              className="expand"
              aria-expanded={open}
              aria-label={`${open ? "Hide" : "Show"} ${noun} of ${label}`}
              onClick={() => {
                setOpen((o) => !o);
              }}
            >
              {icons.next}
            </button>
          ) : (
            <span className="expand-space" />
          )}
          {tile}
          <span className="top-name" title={label}>
            {label}
          </span>
          {isNow && <NowPill />}
          <span className="top-time">
            {block === "games" ? (
              <>
                {fmt(entry.active_ms, seconds)} played
                <span className="detail-afk">
                  {" "}
                  · AFK {fmt(entry.afk_ms, seconds)}
                </span>
              </>
            ) : (
              fmt(entry.used_ms, seconds)
            )}
          </span>
        </div>
        <div className="top-bar">
          <span style={{ width: `${String(pct)}%` }} />
        </div>
      </div>
      {open && (
        <Children block={block} entry={entry} nowPage={nowPage ?? null} />
      )}
    </li>
  );
}

/** A site's pages/videos or an app's window titles, 20 at a time. */
function Children(props: {
  block: Block;
  entry: TopEntry;
  /** The page in front, when the parent is the row in front. */
  nowPage: string | null;
}) {
  const { block, entry, nowPage } = props;
  const { seconds } = useDashboardView();
  const [limit, setLimit] = useState(DETAIL_PAGE);
  const query = useMemo(
    () => childrenQuery(block, entry, limit),
    [block, entry, limit],
  );
  const { value: data, error } = useCard(query, {
    extra: `${entry.id}:${String(limit)}`,
  });
  if (data === null) return <CardError error={error} />;
  const rows = detailRows(data);
  if (rows.length === 0) {
    return <p className="label detail-children">Nothing stored below this.</p>;
  }
  return (
    <div className="detail-children">
      <ul className="top-list">
        {rows.map((r, i) => {
          const isNow = nowPage !== null && data.entries[i]?.url === nowPage;
          return (
            <li key={r.id} className={nowClass(isNow)}>
              <div className="top-row">
                <span
                  className={r.untitled ? "top-name untitled" : "top-name"}
                  title={r.hint}
                >
                  {r.label}
                </span>
                {isNow && <NowPill />}
                <span className="top-time">{fmt(r.usedMs, seconds)}</span>
              </div>
              <div className="top-bar">
                <span style={{ width: `${String(r.pct)}%` }} />
              </div>
            </li>
          );
        })}
      </ul>
      <ShowMore
        shown={rows.length}
        total={data.total}
        onMore={() => {
          setLimit((l) => l + DETAIL_PAGE);
        }}
      />
    </div>
  );
}
