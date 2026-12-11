import { useEffect, useState } from "react";
import {
  statsBlockDetail,
  statsTop,
  toApiError,
  type Block,
  type Detail,
  type Top,
  type TopEntry,
} from "../api";
import { formatDuration } from "../format";
import { icons } from "../shell/icons";
import { SiteTile } from "../site/SiteTile";
import { DETAIL_PAGE, detailRows, expandable, moreCount } from "./detail";
import { topRows } from "./top";
import type { StatsQuery } from "./useDashboardStats";

/**
 * The result of `load`, re-run when `deps` changes; the last result stays
 * while a new one loads, so lists do not flicker on each refresh.
 */
function useLoaded<T>(
  load: () => Promise<T>,
  deps: string,
): { data: T | null; error: string | null } {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let cancelled = false;
    load().then(
      (d) => {
        if (cancelled) return;
        setData(d);
        setError(null);
      },
      (e: unknown) => {
        if (!cancelled) setError(toApiError(e).message);
      },
    );
    return () => {
      cancelled = true;
    };
    // `deps` stands for everything `load` reads.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [deps]);
  return { data, error };
}

const queryDeps = (q: StatsQuery) =>
  `${q.key}:${String(q.untilMs)}:${String(q.version)}`;

/** "Show 20 more" under a list, while some are left out. */
function ShowMore({
  shown,
  total,
  onMore,
}: {
  shown: number;
  total: number;
  onMore: () => void;
}) {
  const n = moreCount(shown, total);
  if (n === 0) return null;
  return (
    <button type="button" className="show-more" onClick={onMore}>
      Show {n} more{" "}
      <span className="show-more-left">({total - shown} left)</span>
    </button>
  );
}

/**
 * Detailed lite (task 4.9, SPEC §9.2): a block's entries for the range,
 * most used first, 20 at a time. Sites open to their pages/videos, apps to
 * their window titles; games show played and AFK time. Stored time only:
 * it follows the 10 s flushes (live seconds arrive with 4.10).
 */
export function DetailedList({
  query,
  block,
}: {
  query: StatsQuery;
  block: Block;
}) {
  const [limit, setLimit] = useState(DETAIL_PAGE);
  const { data: top, error } = useLoaded<Top>(
    () => statsTop(query.arg, block, limit, query.untilMs),
    `${queryDeps(query)}:${String(limit)}`,
  );
  if (error) return <p className="error">{error}</p>;
  const { rows } = topRows(top, limit);
  if (!top || rows.length === 0) {
    return top ? <p className="label">Nothing in this range.</p> : null;
  }
  return (
    <>
      <ul className="top-list detailed-list">
        {rows.map((r, i) => {
          const entry = top.entries[i];
          return (
            <DetailedRow
              key={r.id}
              query={query}
              block={block}
              entry={entry}
              label={r.label}
              tile={<SiteTile tile={r.tile} />}
              pct={r.pct}
            />
          );
        })}
      </ul>
      <ShowMore
        shown={rows.length}
        total={top.total}
        onMore={() => {
          setLimit((l) => l + DETAIL_PAGE);
        }}
      />
    </>
  );
}

/** One top entry; expandable ones open to their children. */
function DetailedRow({
  query,
  block,
  entry,
  label,
  tile,
  pct,
}: {
  query: StatsQuery;
  block: Block;
  entry: TopEntry;
  label: string;
  tile: React.ReactNode;
  pct: number;
}) {
  const [open, setOpen] = useState(false);
  const canOpen = block !== "games" && expandable(entry.key);
  const noun = entry.key.type === "site" ? "pages" : "window titles";
  return (
    <li>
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
        <span className="top-time">
          {block === "games" ? (
            <>
              {formatDuration(entry.active_ms)} played
              <span className="detail-afk">
                {" "}
                · AFK {formatDuration(entry.afk_ms)}
              </span>
            </>
          ) : (
            formatDuration(entry.used_ms)
          )}
        </span>
      </div>
      <div className="top-bar">
        <span style={{ width: `${String(pct)}%` }} />
      </div>
      {open && <Children query={query} block={block} entry={entry} />}
    </li>
  );
}

/** A site's pages/videos or an app's window titles, 20 at a time. */
function Children({
  query,
  block,
  entry,
}: {
  query: StatsQuery;
  block: Block;
  entry: TopEntry;
}) {
  const [limit, setLimit] = useState(DETAIL_PAGE);
  const { data, error } = useLoaded<Detail>(
    () => statsBlockDetail(query.arg, block, entry.key, limit, query.untilMs),
    `${queryDeps(query)}:${String(limit)}`,
  );
  if (error) return <p className="error">{error}</p>;
  if (!data) return null;
  const rows = detailRows(data);
  if (rows.length === 0) {
    return <p className="label detail-children">Nothing stored below this.</p>;
  }
  return (
    <div className="detail-children">
      <ul className="top-list">
        {rows.map((r) => (
          <li key={r.id}>
            <div className="top-row">
              <span
                className={r.untitled ? "top-name untitled" : "top-name"}
                title={r.hint}
              >
                {r.label}
              </span>
              <span className="top-time">{formatDuration(r.usedMs)}</span>
            </div>
            <div className="top-bar">
              <span style={{ width: `${String(r.pct)}%` }} />
            </div>
          </li>
        ))}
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
