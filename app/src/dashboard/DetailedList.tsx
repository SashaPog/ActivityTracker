import { useEffect, useState } from "react";
import {
  statsBlockDetail,
  statsTop,
  toApiError,
  type Block,
  type Detail,
  type Live,
  type Top,
  type TopEntry,
} from "../api";
import { formatDuration } from "../format";
import { icons } from "../shell/icons";
import { SiteTile } from "../site/SiteTile";
import { DETAIL_PAGE, detailRows, expandable, moreCount } from "./detail";
import {
  detailWithLive,
  fitsUntil,
  queryUntil,
  topWithLive,
  type NowRow,
} from "./live";
import { NowPill, nowClass } from "./NowPill";
import { topRows } from "./top";
import type { StatsQuery } from "./useDashboardStats";

/** A stored result and the `untilMs` it was queried with. */
interface Loaded<T> {
  value: T;
  untilMs: number | null;
}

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

/**
 * The live data to add to `loaded` (task 4.10): the current event when it
 * fits the stored part (same settled point), else the last one that did, so
 * a row neither dips nor counts time twice while a flush's re-query is in
 * flight (as the dashboard's totals, 3.5.4).
 */
function useFittingLive(
  loaded: Loaded<{ range: { to_ms: number } }> | null,
  live: Live | null,
): Live | null {
  const [last, setLast] = useState<Live | null>(null);
  if (!loaded) return null;
  const fits = (l: Live | null) =>
    fitsUntil(loaded.untilMs, loaded.value.range.to_ms, l);
  if (fits(live)) {
    if (live !== last) setLast(live);
    return live;
  }
  return last !== null && fits(last) ? last : null;
}

/** A duration, with seconds when the dashboard setting is on (4.10.1). */
const fmt = (ms: number, seconds: boolean) => formatDuration(ms, { seconds });

/**
 * The settled point the lists query up to: taken from the live event
 * itself, so they re-query together with the totals, not one round trip
 * later (task 4.10.1).
 */
function listUntil(
  query: StatsQuery,
  live: Live | null,
  rangeToMs: number | null,
): number | null {
  return live === null ? query.untilMs : queryUntil(live, rangeToMs);
}

const queryDeps = (q: StatsQuery, until: number | null) =>
  `${q.key}:${String(until)}:${String(q.version)}`;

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
 * their window titles; games show played and AFK time. Stored time follows
 * the 10 s flushes; sites and pages add their live time (task 4.10), so the
 * one in front ticks; with the seconds setting every row shows seconds.
 */
export function DetailedList({
  query,
  block,
  live,
  seconds,
  now,
}: {
  query: StatsQuery;
  block: Block;
  live: Live | null;
  /** Every row shows seconds (dashboard setting). */
  seconds: boolean;
  /** The row in front, highlighted (Today only, task 4.10.4). */
  now: NowRow | null;
}) {
  const [limit, setLimit] = useState(DETAIL_PAGE);
  const [rangeTo, setRangeTo] = useState<number | null>(null);
  const until = listUntil(query, live, rangeTo);
  const { data: loaded, error } = useLoaded<Loaded<Top>>(
    () =>
      statsTop(query.arg, block, limit, until).then((value) => {
        setRangeTo(value.range.to_ms);
        return { value, untilMs: until };
      }),
    `${queryDeps(query, until)}:${String(limit)}`,
  );
  const fitting = useFittingLive(loaded, live);
  if (error) return <p className="error">{error}</p>;
  const shown =
    loaded && block === "browser"
      ? topWithLive(loaded.value, fitting)
      : { top: loaded?.value ?? null, current: null };
  const top = shown.top;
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
              live={live}
              seconds={seconds}
              nowPage={
                now?.block === block && now.key === r.id ? now.page : undefined
              }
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
  live,
  seconds,
  nowPage,
}: {
  query: StatsQuery;
  block: Block;
  entry: TopEntry;
  label: string;
  tile: React.ReactNode;
  pct: number;
  live: Live | null;
  seconds: boolean;
  /**
   * Set when this row is the one in front: the page in front below it (or
   * `null`); `undefined` for other rows.
   */
  nowPage: string | null | undefined;
}) {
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
        <Children
          query={query}
          block={block}
          entry={entry}
          live={live}
          seconds={seconds}
          nowPage={nowPage ?? null}
        />
      )}
    </li>
  );
}

/** A site's pages/videos or an app's window titles, 20 at a time. */
function Children({
  query,
  block,
  entry,
  live,
  seconds,
  nowPage,
}: {
  query: StatsQuery;
  block: Block;
  entry: TopEntry;
  live: Live | null;
  seconds: boolean;
  /** The page in front, when the parent is the row in front. */
  nowPage: string | null;
}) {
  const [limit, setLimit] = useState(DETAIL_PAGE);
  const [rangeTo, setRangeTo] = useState<number | null>(null);
  const until = listUntil(query, live, rangeTo);
  const { data: loaded, error } = useLoaded<Loaded<Detail>>(
    () =>
      statsBlockDetail(query.arg, block, entry.key, limit, until).then(
        (value) => {
          setRangeTo(value.range.to_ms);
          return { value, untilMs: until };
        },
      ),
    `${queryDeps(query, until)}:${String(limit)}`,
  );
  const fitting = useFittingLive(loaded, live);
  if (error) return <p className="error">{error}</p>;
  if (!loaded) return null;
  // Only a site's pages have live time (by URL).
  const data =
    entry.key.type === "site"
      ? detailWithLive(loaded.value, fitting).detail
      : loaded.value;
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
