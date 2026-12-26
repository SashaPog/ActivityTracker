import { useMemo, useState, type ReactNode } from "react";
import {
  statsBlockDetail,
  type Block,
  type Detail,
  type TopEntry,
} from "../api";
import { formatDuration } from "../format";
import { icons } from "../shell/icons";
import {
  DETAIL_PAGE,
  detailRows,
  expandable,
  foldShort,
  type DetailRow,
} from "./detail";
import { CardError, useCard, useDashboardView } from "./DashboardView";
import { detailWithLive } from "./live";
import { NowPill, nowClass } from "./NowPill";
import { ShowMore } from "./ShowMore";
import { FILTER_LIMIT, inState } from "./stateFilter";
import type { CardQuery } from "./useCardStats";

/** A duration, with seconds when the dashboard setting is on (4.10.1). */
const fmt = (ms: number, seconds: boolean) => formatDuration(ms, { seconds });

/** What the top entry holds, `limit` rows: a site's pages or an app's titles. */
function childrenQuery(
  block: Block,
  { id, key }: Pick<TopEntry, "id" | "key">,
  limit: number,
): CardQuery<Detail, Detail> {
  return {
    fetch: (range, until) =>
      statsBlockDetail({
        range,
        until_ms: until,
        block,
        key,
        limit,
      }),
    rangeTo: (d) => d.range.to_ms,
    combine: (d, live) => detailWithLive(d, live, { block, parent: id }),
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
  /** Its titles or pages are not listed (task F.1.14). */
  oneRow: boolean;
  onOneRow: (on: boolean) => void;
}) {
  const { block, entry, label, tile, pct, nowPage, oneRow, onOneRow } = props;
  const { seconds, only } = useDashboardView();
  const [open, setOpen] = useState(false);
  const isNow = nowPage !== undefined;
  const canOpen = block !== "games" && expandable(entry.key);
  const noun = entry.key.type === "site" ? "pages" : "window titles";
  return (
    <li>
      <div className={isNow ? "row-box now" : "row-box"}>
        <div className="top-row">
          <Leading
            canOpen={canOpen}
            open={open}
            oneRow={oneRow}
            label={label}
            noun={noun}
            onToggle={() => {
              setOpen((o) => !o);
            }}
            onSplit={() => {
              onOneRow(false);
              setOpen(true);
            }}
          />
          {tile}
          <span className="top-name" title={label}>
            {label}
          </span>
          {isNow && <NowPill />}
          <span className="top-time">
            {block === "games" && !only ? (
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
      {open && !oneRow && (
        <Children
          block={block}
          entry={entry}
          nowPage={nowPage ?? null}
          onJoin={() => {
            onOneRow(true);
          }}
        />
      )}
    </li>
  );
}

/**
 * In front of a row: the arrow that opens it, the button that lists its
 * parts again when it is kept as one row, or nothing.
 */
function Leading(props: {
  canOpen: boolean;
  open: boolean;
  oneRow: boolean;
  label: string;
  noun: string;
  onToggle: () => void;
  onSplit: () => void;
}) {
  const { canOpen, open, oneRow, label, noun } = props;
  if (!canOpen) return <span className="expand-space" />;
  if (oneRow) {
    const text = `List the ${noun} of ${label} again`;
    return (
      <button
        type="button"
        className="expand"
        aria-label={text}
        title={text}
        onClick={props.onSplit}
      >
        ＋
      </button>
    );
  }
  return (
    <button
      type="button"
      className="expand"
      aria-expanded={open}
      aria-label={`${open ? "Hide" : "Show"} ${noun} of ${label}`}
      onClick={props.onToggle}
    >
      {icons.next}
    </button>
  );
}

/** A site's pages/videos or an app's window titles, 20 at a time. */
function Children(props: {
  block: Block;
  entry: TopEntry;
  /** The page in front, when the parent is the row in front. */
  nowPage: string | null;
  /** Keeps the entry as one row. */
  onJoin: () => void;
}) {
  const { block, entry, nowPage, onJoin } = props;
  const { only } = useDashboardView();
  const [limit, setLimit] = useState(DETAIL_PAGE);
  const asked = only ? FILTER_LIMIT : limit;
  const { id, key } = entry;
  const query = useMemo(
    () => childrenQuery(block, { id, key }, asked),
    [block, id, key, asked],
  );
  const { value, error } = useCard(query, {
    extra: `${entry.id}:${String(asked)}`,
  });
  if (value === null) return <CardError error={error} />;
  const filtered = inState(value, only);
  const data = { ...filtered, entries: filtered.entries.slice(0, limit) };
  const rows = detailRows(data);
  if (rows.length === 0) {
    return <p className="label detail-children">Nothing stored below this.</p>;
  }
  return (
    <div className="detail-children">
      <ChildRows rows={rows} data={data} nowPage={nowPage} />
      <ShowMore
        shown={rows.length}
        total={data.total}
        onMore={() => {
          setLimit((l) => l + DETAIL_PAGE);
        }}
      />
      <button type="button" className="detail-join" onClick={onJoin}>
        Show as one row
      </button>
    </div>
  );
}

/** The pages or titles, the short ones folded into "Other". */
function ChildRows(props: {
  rows: DetailRow[];
  data: Detail;
  nowPage: string | null;
}) {
  const { rows, data, nowPage } = props;
  const { seconds } = useDashboardView();
  const [all, setAll] = useState(false);
  const front = (i: number) =>
    nowPage !== null && data.entries[i]?.url === nowPage;
  const { shown, folded } = foldShort(rows, (_, i) => front(i));
  const listed = all ? rows : shown;
  const otherMs = folded.reduce((sum, r) => sum + r.usedMs, 0);
  return (
    <ul className="top-list">
      {listed.map((r) => {
        const isNow = front(rows.indexOf(r));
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
      {folded.length > 0 && (
        <li>
          <div className="top-row">
            <button
              type="button"
              className="detail-other"
              aria-expanded={all}
              onClick={() => {
                setAll((a) => !a);
              }}
            >
              {all ? "Fold the short ones" : `Other (${String(folded.length)})`}
            </button>
            {!all && <span className="top-time">{fmt(otherMs, seconds)}</span>}
          </div>
        </li>
      )}
    </ul>
  );
}
